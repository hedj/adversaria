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
    forall(retract(outline_ref(_, _, Ref)), erase(Ref)).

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
    fresh_server,
    retractall(user:node_def(Id, _)),
    forall(nth1(S, Facts, F), (assertz(user:F, R), assertz(user:fact_ref(S, F, R)))),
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

%   The guarded one-value constraint the reader writes for "Nothing has
%   more than 1 lead" (docs/design.md § Time), over these facts.
one_lead(Id, Facts, V) :-
    Body = (lead(W, A), lead(W, B), A \== B, coincide(lead(W, A), lead(W, B))),
    constraint_over(Id, [W, A, B], Body, Facts),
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

%   Catches the guard refused as a call a definition may not make, or
%   planted as a fact, so that the planted check proves nothing of it.
test(the_guarded_constraint_is_allowed_and_fires_on_a_planted_violation) :-
    Body = (lead(W, A), lead(W, B), A \== B, coincide(lead(W, A), lead(W, B))),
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

:- end_tests(time).

%   server.pl's own main serves standard input; this file's runs the tests.
:- initialization((run_tests -> halt(0) ; halt(1)), main).
