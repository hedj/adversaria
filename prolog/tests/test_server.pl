:- encoding(utf8).
% Tests of prolog/server.pl, served over memory files as the memex talks
% to it. Each test says what fault it catches.
% Run: swipl -g run_tests -t halt prolog/tests/test_server.pl

:- consult('../server').
:- use_module(library(plunit)).
:- use_module(library(memfile)).

:- dynamic known/1.              % the atom numbers the client knows

%   A fresh server's replies, Type-Req-Cells, to messages, Type-Req-Terms.
%   The client knows the atoms it sends (it asked for them with ATOM) and
%   those announced to it.
served(Msgs, Replies) :-
    fresh_server,
    retractall(known(_)), assertz(known(0)), assertz(known(1)),
    new_memory_file(Sent),
    setup_call_cleanup(open_memory_file(Sent, write, W, [encoding(octet)]),
                       forall(member(M, Msgs), send(W, M)), close(W)),
    new_memory_file(Got),
    setup_call_cleanup(open_memory_file(Sent, read, In, [encoding(octet)]),
                       setup_call_cleanup(open_memory_file(Got, write, Out, [encoding(octet)]),
                                          served_once(In, Out), close(Out)),
                       close(In)),
    setup_call_cleanup(open_memory_file(Got, read, R, [encoding(octet)]),
                       replies(R, Replies), close(R)).

%   Serve, and fail if serving left a choice point: one per message grows
%   the local stack without limit.
served_once(In, Out) :-
    call_cleanup(serve(In, Out), Det = true),
    (   Det == true -> true ; format(user_error, "serve/2 left a choice point~n", []), fail ).

%   The server as it starts: no atoms numbered, no queries, no facts.
fresh_server :-
    reset_atoms,
    forall(retract(query_engine(_, E)), engine_destroy(E)),
    forall(retract(fact_ref(_, _, Ref)), erase(Ref)),
    forall(retract(outline_ref(_, _, Ref)), erase(Ref)),
    retractall(time_ref(_, _, _, _)).

%   A fresh server holding these facts, stored as the memex stores them,
%   numbered from 1.
holding(Facts) :-
    fresh_server,
    forall(nth1(S, Facts, F), store_fact(F, S)).

send(W, Type-Req-Terms) :-
    terms_cells(Terms, Cells, _, _),
    atoms_in(Cells, Nos), forall(member(No, Nos), assertz(known(No))),
    write_message(W, Type, Req, Cells).

replies(In, Rs) :-
    (   read_message(In, T, Req, Cells) -> Rs = [T-Req-Cells|Rs1], replies(In, Rs1) ; Rs = [] ).

%   The atom numbers in cells: atoms and functors, not inside blobs.
atoms_in([], []).
atoms_in([C|Cs], Nos) :-
    Tag is C >> 29, V is C /\ 0x1fffffff,
    (   Tag =:= 4 -> W is (V + 3) // 4, length(Ws, W), append(Ws, Rest, Cs), atoms_in(Rest, Nos)
    ;   Tag =:= 2 -> Nos = [V|Nos1], atoms_in(Cs, Nos1)
    ;   Tag =:= 3 -> No is V /\ 0x1fffff, Nos = [No|Nos1], atoms_in(Cs, Nos1)
    ;   atoms_in(Cs, Nos)
    ).

%   Every atom a reply uses was announced before it, or sent.
announced([]).
announced([atom_is-_-[C|_]|Rs]) :- !, No is C /\ 0x1fffffff, assertz(known(No)), announced(Rs).
announced([T-Req-Cells|Rs]) :-
    atoms_in(Cells, Nos),
    forall(member(No, Nos),
           (   known(No) -> true
           ;   format(user_error, "~w ~w uses atom ~w, never announced~n", [T, Req, No]), fail
           )),
    announced(Rs).

:- begin_tests(server).

test(serving_leaves_no_choice_point) :-
    % Catches handle/4's last clause, whose variable first argument left a
    % choice point on every message: the server's local stack grew 195 MB
    % over 400,000 messages (the code review, C-B5).
    served([query-1-[true], next-1-[1], cancel-2-[], atom-3-["x"]], _).

test(an_encoding_that_fails_leaves_no_atom_unannounced) :-
    % Catches atoms numbered by an encoding that then failed: the answer
    % 1r3 cannot be encoded, nor can the error that holds it, but
    % protocol_error was numbered on the way, so the next error used it
    % unannounced and the client could never decode it (the code review,
    % C-B1).
    served([query-1-[_ is 1 rdiv 3], next-1-[1], next-9-[1]], Rs),
    announced(Rs).

test(an_answer_too_long_to_send_finishes_its_query) :-
    % Catches the engine of a query whose answer is too long for one
    % message left alive for good: the send was outside the catch that
    % finishes the query (the code review, C-B4).
    served([query-1-[findall(a, between(1, 70000, _), _)], next-1-[1]], Rs),
    last(Rs, done-1-[_|Error]),
    cells_terms(Error, [protocol_error(message_too_long(_))], _),
    \+ query_engine(1, _).

test(an_error_too_long_to_send_is_sent_short) :-
    % Catches an error term over 0xffff words, which the server tried to
    % send whole, so message_too_long escaped serve/2 and killed the
    % server: query 3 was never served (the code review, C-B3).
    served([query-2-[(findall(a, between(1, 70000, _), L), _ is L + 1)], next-2-[1],
            query-3-[true], next-3-[1]], Rs),
    memberchk(done-2-[_|Error], Rs), cells_terms(Error, [Text], _), string(Text),
    memberchk(answer-3-_, Rs).

:- end_tests(server).

%   A constraint of a body, by node id, over these facts, each a belief.
constraint_over(Id, Vars, Body, Facts) :-
    holding(Facts),
    retractall(user:node_def(Id, _)),
    assertz(user:node_def(Id, constraint(c, Vars, Body))).

:- begin_tests(constraints).

%   Catches a built-in vetted once for an evaluation (dataflow.pl,
%   compiled/2) that is then called unvetted: a body kept without the
%   check a definition gets still may not run shell/1.
test(a_built_in_not_allowed_is_refused_when_the_rule_is_read,
     [error(permission_error(call, not_allowed, shell/1))]) :-
    constraint_over(901, [X], (date(X, _), shell(true)), [date(a, 1)]),
    user:node(901, _).

%   Catches a goal bound only as the body runs, which no check before the
%   first solution can vet, refused, or left unchecked.
test(a_goal_bound_as_the_rule_runs_is_vetted_then, [V == [[date(a, 1)]-[belief(1, wants(date(a, 1))), belief(2, date(a, 1))]]]) :-
    constraint_over(902, [G], (wants(G), G), [wants(date(a, 1)), date(a, 1)]),
    user:node(902, V).

%   Catches a goal bound only as the body runs taken for a fact to look
%   up: bound to a built-in, it must be vetted, and shell/1 refused.
test(a_goal_bound_to_a_built_in_as_the_rule_runs_is_refused,
     [error(permission_error(call, not_allowed, shell/1))]) :-
    constraint_over(903, [G], (wants(G), G), [wants(shell(true))]),
    user:node(903, _).

:- end_tests(constraints).

:- begin_tests(time).

%   The one-value constraint the reader writes for "Nothing has more than
%   1 lead" (docs/design.md § Time), and the same with the guard that the
%   reader wrote before 4 December 2026, which a journal keeps.
lead_body(now, [W, A, B], (lead(W, A), lead(W, B), A \== B)).
lead_body(guarded, [W, A, B], (lead(W, A), lead(W, B), A \== B, coincide(lead(W, A), lead(W, B)))).

%   The view of the constraint over these facts, which the guard leaves
%   as it is.
one_lead(Id, Facts, V) :-
    lead_view(now, Id, Facts, V),
    lead_view(guarded, Id, Facts, VG),
    assertion(VG == V).

lead_view(Form, Id, Facts, V) :-
    lead_body(Form, Vars, Body),
    constraint_over(Id, Vars, Body, Facts),
    user:node(Id, V).

%   Catches readings at different times taken for two values at once.
test(readings_in_different_years_are_a_change, [V == []]) :-
    one_lead(911, [lead(w, 18), holds_at(lead(w, 18), 2024),
                   lead(w, 9), holds_at(lead(w, 9), 2023)], V).

%   Catches the guard passing readings that may share a time: the same
%   year, a year and a month (March of which year?), and a reading with
%   no time at all.
test(readings_that_may_share_a_time_conflict) :-
    one_lead(912, [lead(w, 18), holds_at(lead(w, 18), 2024),
                   lead(w, 9), holds_at(lead(w, 9), 2024)], V1),
    assertion(V1 \== []),
    one_lead(913, [lead(w, 18), holds_at(lead(w, 18), 2024),
                   lead(w, 9), holds_at(lead(w, 9), march)], V2),
    assertion(V2 \== []),
    one_lead(914, [lead(w, 18), holds_at(lead(w, 18), 2024), lead(w, 9)], V3),
    assertion(V3 \== []).

%   Catches a month and a day, or two days, compared wrongly: a day in
%   March and one in June are apart; March and a day in March are not.
test(days_and_months_are_compared_by_month) :-
    one_lead(915, [lead(w, 18), holds_at(lead(w, 18), date(2024, 3, 15)),
                   lead(w, 9), holds_at(lead(w, 9), june)], V1),
    assertion(V1 == []),
    one_lead(916, [lead(w, 18), holds_at(lead(w, 18), date(2024, 3, 15)),
                   lead(w, 9), holds_at(lead(w, 9), march)], V2),
    assertion(V2 \== []).

%   Catches two times compared in one order and not the other: the
%   one-value constraint tries both orders, and so hides such a fault,
%   but a constraint written with coincide/2 need not.
test(times_are_apart_in_either_order) :-
    forall(member(T1-T2, [2023-2024, march-june, date(2024, 3, 15)-date(2024, 3, 16),
                          2023-date(2024, 3, 15), june-date(2024, 3, 15)]),
           ( assertion(user:times_apart(T1, T2)), assertion(user:times_apart(T2, T1)) )),
    forall(member(T1-T2, [2024-date(2024, 3, 15), march-date(2024, 3, 15), 2024-march,
                          past-2024, past-march]),
           ( assertion(\+ user:times_apart(T1, T2)), assertion(\+ user:times_apart(T2, T1)) )).

%   Catches a time that a source claims left out of the guard, as it
%   would be in a negation, which is proved from beliefs alone.
test(a_claimed_time_counts, [V == []]) :-
    one_lead(917, [lead(w, 18), holds_at(lead(w, 18), 2024),
                   claims("Council", lead(w, 9)),
                   claims("Council", holds_at(lead(w, 9), 2023))], V).

%   Catches a reading given the times that another source states of it:
%   a reading with no time of its own holds at every time, so it
%   conflicts with one of 2023, whatever time the council gives it. The
%   guard read every source's times, and so passed it.
test(a_reading_has_the_times_of_its_own_source) :-
    Facts = [lead(w, 18), lead(w, 9), holds_at(lead(w, 9), 2023),
             claims("Council", holds_at(lead(w, 18), 2024))],
    lead_view(now, 918, Facts, V),
    assertion(V \== []),
    lead_view(guarded, 918, Facts, VG),
    assertion(VG == []).

%   Catches the guard refused as a call a definition may not make, or
%   planted as a fact, so that the planted check proves nothing of it.
test(the_guarded_constraint_is_allowed_and_fires_on_a_planted_violation) :-
    lead_body(guarded, [W, A, B], Body),
    user:check_definition(Body),
    user:plant_check([W, A, B], Body, Result),
    assertion(Result = fires(_)),
    Result = fires(Planted),
    assertion(\+ memberchk(coincide(_, _), Planted)).

%   Catches the latest reading taken by its value, not its time; a
%   reading of another well counted against it; or a month, of no year,
%   put before or after a year.
test(the_latest_reading_is_the_one_no_other_follows) :-
    Facts = [lead(w, 18), holds_at(lead(w, 18), 2024),
             lead(w, 12), holds_at(lead(w, 12), 2025),
             lead(v, 30), holds_at(lead(v, 30), 2026)],
    constraint_over(918, [], true, Facts),
    findall(V, user:latest(lead(w, V)), Latest),
    assertion(Latest == [12]),
    assertion(user:time_before(2024, date(2025, 1, 1))),
    assertion(\+ user:time_before(march, 2025)),
    assertion(\+ user:time_before(2025, march)).

%   Catches a span compared as a point, its stop taken to include the
%   time it stops at, or an open end that closes: a reading holds within
%   its span and nowhere else (docs/design.md § More of time).
test(a_reading_holds_within_its_span_only) :-
    Lead = lead(w, 18), Other = lead(w, 9),
    forall(member(S-T-Conflict,
                  [span(2024, 2025)-span(2025, open)-no,
                   span(open, 2025)-date(2024, 12, 31)-yes,
                   span(open, 2025)-1900-yes,
                   span(2024, open)-2023-no,
                   span(2024, open)-2030-yes,
                   span(2024, open)-march-yes,
                   span(2024, 2026)-span(2025, 2027)-yes]),
           ( lead_view(now, 919, [Lead, holds_at(Lead, S), Other, holds_at(Other, T)], V),
             ( Conflict == yes -> assertion(V \== []) ; assertion(V == []) ) )).

%   Catches spans compared in one order and not the other, or by their
%   start or end alone.
test(spans_are_apart_in_either_order) :-
    forall(member(T1-T2, [span(2024, 2025)-2025, span(open, 2025)-span(2025, open),
                          span(2024, 2025)-date(2025, 1, 1), span(date(2024, 3, 16), open)-date(2024, 3, 15)]),
           ( assertion(user:times_apart(T1, T2)), assertion(user:times_apart(T2, T1)) )),
    forall(member(T1-T2, [span(open, 2025)-date(2024, 12, 31), span(2024, open)-march,
                          span(2024, 2026)-span(2025, 2027), span(open, open)-2024]),
           ( assertion(\+ user:times_apart(T1, T2)), assertion(\+ user:times_apart(T2, T1)) )).

%   Catches spans left out of "the latest", or one put after another it
%   overlaps. Each reading is asked of, as a question asks of each
%   answer.
test(the_latest_orders_spans) :-
    holding([lead(w, 18), holds_at(lead(w, 18), span(2024, 2025)),
             lead(w, 12), holds_at(lead(w, 12), span(2025, open))]),
    findall(V, ( member(V, [12, 18]), user:latest(lead(w, V)) ), L1),
    assertion(L1 == [12]),
    holding([lead(w, 18), holds_at(lead(w, 18), span(2024, open)),
             lead(w, 12), holds_at(lead(w, 12), 2025)]),
    findall(V, ( member(V, [12, 18]), user:latest(lead(w, V)) ), L2),
    assertion(L2 == [12, 18]).

:- end_tests(time).

:- begin_tests(rules_over_time).

%   The budget's cost rule, as the reader reads it (docs/design.md § Rules
%   over time).
cost_rule(rule_def(1, cost(C), (box(repair, R), box(survey, S), C is R + S))).

%   A fresh server holding the cost rule, as fact 1, and these facts.
costing(Facts) :-
    cost_rule(Rule),
    holding([Rule|Facts]).

%   The times at which the cost is C, as a question asks them.
cost_times(C, Ts) :-
    findall(T, user:beliefs(holds_at(cost(C), T)), Ts0),
    sort(Ts0, Ts).

%   Catches a rule that combines facts whatever their times: a repair of
%   2024 and a survey of 2025 share no time, so they give no cost.
test(conditions_at_times_apart_conclude_nothing, [fail]) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    user:beliefs(cost(_)).

%   Catches a conclusion given no time, or the wrong one: it holds at the
%   narrowest time its conditions share, and at none if they have none.
test(a_conclusion_holds_at_the_time_its_conditions_share) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), date(2024, 3, 15))]),
    cost_times(1600, T1),
    assertion(T1 == [date(2024, 3, 15)]),
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024), box(survey, 400)]),
    cost_times(1600, T2),
    assertion(T2 == [2024]),
    costing([box(repair, 1200), box(survey, 400)]),
    assertion(user:beliefs(cost(1600))),
    cost_times(_, T3),
    assertion(T3 == []).

%   Catches a time lost or kept wrongly where two meet: a year and a month
%   (March of which year?) keep both; past gives way to any other time; a
%   fact with two times meets each.
test(times_meet) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), march)]),
    cost_times(1600, T1),
    assertion(T1 == [2024, march]),
    costing([box(repair, 1200), holds_at(box(repair, 1200), past),
             box(survey, 400), holds_at(box(survey, 400), 2024)]),
    cost_times(1600, T2),
    assertion(T2 == [2024]),
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             holds_at(box(repair, 1200), 2025),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    cost_times(1600, T3),
    assertion(T3 == [2025]).

%   Catches a fact's time read from another source: the council's time
%   for the survey is the council's claim, not the user's survey's time.
test(a_fact_holds_at_the_times_its_own_source_states) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024), box(survey, 400),
             claims("Council", holds_at(box(survey, 400), 2025))]),
    cost_times(1600, Ts),
    assertion(Ts == [2024]).

%   Catches a constraint that compares a cost of one year with a fund of
%   another, and one that no longer fires when they share a year.
test(a_constraint_compares_facts_of_one_time) :-
    cost_rule(Rule),
    Body = (cost(C), box(fund, F), C > F),
    Facts = [Rule, box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 900), box(fund, 2000)],
    constraint_over(921, [C, F], Body, [holds_at(box(fund, 2000), 2025)|Facts]),
    user:node(921, V1),
    assertion(V1 == []),
    constraint_over(922, [C, F], Body, [holds_at(box(fund, 2000), 2024)|Facts]),
    user:node(922, V2),
    assertion(V2 = [[2100, 2000]-_]).

%   Catches a claim's time not read from its source, so that a survey the
%   council claims for 2025 disagrees with a repair of 2024.
test(a_claim_holds_at_the_times_its_source_claims) :-
    cost_rule(Rule),
    Body = (cost(C), box(fund, F), C > F),
    Facts = [Rule, box(repair, 1200), holds_at(box(repair, 1200), 2024),
             claims("Council", box(survey, 900)), box(fund, 2000)],
    constraint_over(923, [C, F], Body,
                    [claims("Council", holds_at(box(survey, 900), 2025))|Facts]),
    user:node(923, V1),
    assertion(V1 == []),
    constraint_over(924, [C, F], Body,
                    [claims("Council", holds_at(box(survey, 900), 2024))|Facts]),
    user:node(924, V2),
    assertion(V2 = [[2100, 2000]-_]).

%   Catches a view or a question that pairs facts of different times.
test(a_view_pairs_facts_of_one_time, [fail]) :-
    holding([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    user:prove((box(repair, _), box(survey, _)), _).

%   Catches latest/1 and coincide/2 blind to a concluded fact's times.
test(a_concluded_fact_has_its_times_for_latest_and_coincide) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(repair, 1100), holds_at(box(repair, 1100), 2025), box(survey, 400)]),
    findall(C, user:latest(cost(C)), L),
    assertion(L == [1500]),
    assertion(\+ user:coincide(cost(1600), cost(1500))),
    assertion(user:coincide(cost(1600), box(survey, 400))).

%   Catches a concluded fact's time proved by one prover and not another:
%   a view's, a constraint's, and a rule's body that a constraint uses.
test(each_prover_proves_a_concluded_facts_time) :-
    cost_rule(Rule),
    Facts = [Rule, box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(repair, 1300), holds_at(box(repair, 1300), 2025), box(survey, 400)],
    holding(Facts),
    findall(C-T-P, user:prove(holds_at(cost(C), T), P), Viewed),
    assertion(Viewed == [1600-2024-[2, 6], 1700-2025-[4, 6]]),
    constraint_over(925, [C1], (holds_at(cost(C1), 2025), C1 > 1000), Facts),
    user:node(925, V1),
    assertion(V1 = [[1700]-_]),
    Rise = rule_def(7, rise(D), (holds_at(cost(A), 2024), holds_at(cost(B), 2025), D is B - A)),
    append(Facts, [Rise], Risen),
    constraint_over(926, [D2], (rise(D2), D2 > 0), Risen),
    user:node(926, V2),
    assertion(V2 = [[100]-_]).

%   Catches a time the user took back still found by its fact.
test(a_time_taken_back_is_gone) :-
    costing([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    assertion(\+ user:beliefs(cost(_))),
    user:erase_fact(holds_at(box(survey, 400), 2025), 5),
    assertion(user:beliefs(cost(1600))).

%   Catches a body that names the times taken for one that names the
%   facts: the times alone compare two years; the facts must share one.
test(naming_the_times_compares_them) :-
    holding([lead(w, 18), holds_at(lead(w, 18), 2024),
             lead(w, 12), holds_at(lead(w, 12), 2025)]),
    findall(D, user:beliefs((holds_at(lead(w, A), 2024), holds_at(lead(w, B), 2025),
                             D is A - B)), Ds),
    assertion(Ds == [6]),
    assertion(\+ user:beliefs((lead(w, A2), holds_at(lead(w, A2), 2024),
                               lead(w, B2), holds_at(lead(w, B2), 2025)))).

%   Catches a negation read at any time, or at a time other than the
%   goals before it leave (docs/design.md § More of time): no survey is
%   known in 2024, the time of the repair, so the negation holds then,
%   and the body holds in 2024; a survey of 2024 blocks it; a negation
%   first in a body is read at every time; and a time named before it
%   is the time it is read at.
test(a_negation_reads_at_the_times_before_it) :-
    holding([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    findall(W, user:prove((box(repair, _), \+ box(survey, _)), _, W), Ws),
    assertion(Ws == [[[2024]]]),
    assertion(\+ user:beliefs((\+ box(survey, _), box(repair, _)))),
    holding([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2024)]),
    assertion(\+ user:beliefs((box(repair, _), \+ box(survey, _)))),
    holding([box(repair, 1200), holds_at(box(repair, 1200), 2024),
             holds_at(box(repair, 1200), 2025),
             box(survey, 400), holds_at(box(survey, 400), 2025)]),
    findall(W, user:prove((box(repair, _), \+ box(survey, _)), _, W), Ws2),
    assertion(Ws2 == [[[2024]]]),
    holding([box(repair, 1200), box(survey, 400), holds_at(box(survey, 400), 2025)]),
    assertion(\+ user:beliefs((box(repair, _), \+ box(survey, _)))),
    findall(W, user:prove((box(repair, _), during(2024), \+ box(survey, _)), _, W), Ws3),
    assertion(Ws3 == [[[2024]]]),
    catch(user:beliefs((box(repair, _), \+ fact_ref(_, _, _))), E, true),
    assertion(subsumes_term(error(permission_error(call, not_allowed, fact_ref/3), _), E)).

%   Catches a negation in a constraint or a rule's body read at any time,
%   as each of the other two provers proves it.
test(each_prover_reads_a_negation_at_the_times_before_it) :-
    Facts = [box(repair, 1200), holds_at(box(repair, 1200), 2024),
             box(survey, 400), holds_at(box(survey, 400), 2025)],
    constraint_over(927, [R], (box(repair, R), \+ box(survey, _)), Facts),
    user:node(927, V),
    assertion(V = [[1200]-_]),
    Rules = [rule_def(1, unsurveyed(R2), (box(repair, R2), \+ box(survey, _))),
             rule_def(2, flagged(X), (unsurveyed(X), X > 1000))],
    append(Rules, Facts, Held),
    constraint_over(928, [Y], flagged(Y), Held),
    user:node(928, V2),
    assertion(V2 = [[1200]-_]).

%   Catches during(T) not holding at T alone in each prover: a rule, a
%   constraint and a question each read the time named.
test(a_body_holds_at_the_time_it_names) :-
    Facts = [lead(w, 18), holds_at(lead(w, 18), 2024),
             lead(w, 12), holds_at(lead(w, 12), 2025), lead(v, 20),
             checked(v), holds_at(checked(v), 2025)],
    Rule = rule_def(1, unsafe(W), (lead(W, L), L > 15, during(2024))),
    holding([Rule|Facts]),
    findall(W1-T, user:beliefs(holds_at(unsafe(W1), T)), Unsafe),
    msort(Unsafe, U),
    assertion(U == [v-2024, w-2024]),
    findall(A, user:beliefs((lead(w, A), during(2025))), Asked),
    assertion(Asked == [12]),
    findall(A2, user:beliefs((lead(w, A2), during(span(2024, open)))), Asked2),
    msort(Asked2, Both),
    assertion(Both == [12, 18]),
    constraint_over(929, [W2], (lead(W2, 18), during(2025)), Facts),
    user:node(929, V1),
    assertion(V1 == []),
    constraint_over(930, [W3], (lead(W3, 18), during(2024)), Facts),
    user:node(930, V2),
    assertion(V2 = [[w]-_]),
    constraint_over(931, [W4], (unsafe(W4), checked(W4)), [Rule|Facts]),
    user:node(931, V3),
    assertion(V3 == []).

%   Catches spans that meet in the wrong time: the overlap of their runs
%   of days, written as the narrowest time, and kept beside a month.
test(spans_meet_in_their_overlap) :-
    forall(member(R-S-Ts,
                  [span(2023, 2026)-2025-[2025],
                   span(2024, 2026)-span(2025, 2027)-[2025],
                   span(date(2024, 6, 1), open)-2024-[span(date(2024, 6, 1), 2025)],
                   span(2024, open)-date(2025, 3, 1)-[date(2025, 3, 1)],
                   span(2024, 2025)-2024-[2024],
                   span(date(2024, 1, 1), open)-2024-[2024],
                   2024-span(date(2024, 1, 1), open)-[2024],
                   span(2024, 2026)-march-[march, span(2024, 2026)]]),
           ( costing([box(repair, 1200), holds_at(box(repair, 1200), R),
                      box(survey, 400), holds_at(box(survey, 400), S)]),
             cost_times(1600, Times),
             assertion(Times == Ts) )).

%   Catches a time finer than a day, or a month of a year, not covering
%   its run of seconds (docs/design.md § Granules of time): a minute not
%   within its day, two minutes or two seconds taken to coincide, a month
%   of a year not within its year or its month of no year, or a day not
%   within its month of a year.
test(times_of_every_granule_meet_in_their_overlap) :-
    Minute = date(2026, 12, 15, 12, 0),
    forall(member(R-S-Ts,
                  [date(2026, 12, 15)-Minute-[Minute],
                   Minute-date(2026, 12, 15, 12, 0, 30)-[date(2026, 12, 15, 12, 0, 30)],
                   2026-date(2026, 12)-[date(2026, 12)],
                   date(2026, 12)-december-[date(2026, 12)],
                   date(2026, 12)-date(2026, 12, 15)-[date(2026, 12, 15)],
                   span(Minute, open)-date(2026, 12, 15)-[span(Minute, date(2026, 12, 16))],
                   span(open, date(2026, 12, 15, 13, 0))-Minute-[Minute]]),
           ( costing([box(repair, 1200), holds_at(box(repair, 1200), R),
                      box(survey, 400), holds_at(box(survey, 400), S)]),
             cost_times(1600, Times),
             assertion(Times == Ts) )),
    forall(member(R-S, [Minute-date(2026, 12, 15, 12, 1),
                        date(2026, 12, 15, 12, 0, 0)-date(2026, 12, 15, 12, 0, 1),
                        date(2026, 12)-november,
                        date(2026, 12)-date(2027, 1),
                        date(2026, 11, 30, 23, 59)-date(2026, 12)]),
           ( costing([box(repair, 1200), holds_at(box(repair, 1200), R),
                      box(survey, 400), holds_at(box(survey, 400), S)]),
             cost_times(1600, Times),
             assertion(Times == []) )).

%   Catches a state stated for a day not held over all of it: a reading
%   of the day breaks a negation at a minute of that day, and a reading
%   at a minute breaks a negation of its day, but not of the next.
test(a_reading_of_a_day_holds_at_each_minute_of_it) :-
    Facts = [lead(w, 18), holds_at(lead(w, 18), date(2026, 12, 15))],
    constraint_over(932, [W], (lead(W, 18), during(date(2026, 12, 15, 12, 0))), Facts),
    user:node(932, V1),
    assertion(V1 = [[w]-_]),
    AtMinute = [lead(w, 18), holds_at(lead(w, 18), date(2026, 12, 15, 12, 0))],
    constraint_over(933, [W2], (lead(W2, 18), during(date(2026, 12, 15))), AtMinute),
    user:node(933, V2),
    assertion(V2 = [[w]-_]),
    constraint_over(934, [W3], (lead(W3, 18), during(date(2026, 12, 16))), AtMinute),
    user:node(934, V3),
    assertion(V3 == []).

:- end_tests(rules_over_time).

%   server.pl's own main serves standard input; this file's runs the tests.
:- initialization((run_tests -> halt(0) ; halt(1)), main).
