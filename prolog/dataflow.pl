:- encoding(utf8).
/** <module> The dataflow graph: constraints and derived values as nodes

(docs/design.md § Dataflow, § Claims and beliefs.) Loaded by server.pl into
the user module.

A node is defined by a fact node_def(Id, Def), asserted from the journal
like any fact, so it can be undone or retracted like any fact:

* constraint(Name, Vars, Body): a denial, `false :- Body`. Its value is the
  list of Vars-Provenance pairs for which Body holds. Each literal of Body
  that is not a built-in is matched against beliefs (belief(Seq)) and against
  claims (claim(Source, Seq)). A solution resting on beliefs alone is a
  violation; one that rests on a claim is a disagreement between sources.
* query(Vars, Goal): a derived value: the list of Vars for which Goal holds
  over beliefs only.

node/2 is tabled incrementally, so after a change SWI-Prolog recomputes only
the nodes whose facts changed (milestone 0's spike showed this per call
variant). Each evaluation bumps a counter, read by node_evals/2.

A fact is a belief or a claim: the server records every fact with its
journal seq in fact_ref/3; a claim is the fact claims(Source, P).
*/

:- use_module(calendar, [calendar_month/2, time_run/3, time_ends/3, normal_time/2, times_apart/2,
                          time_month/2]).

:- dynamic([node_def/2, fact_ref/3, time_ref/4], [incremental(true)]).
%   The outline's facts are no beliefs (outline_predicate/1). The server
%   keeps their clauses in outline_ref/3, which is not incremental, and
%   goals read them through their own predicates, which are. In
%   fact_ref/3, each one changed was checked against every call of
%   fact_ref/3 that a table had made: with a rule over 10,000 dates, 11 ms
%   for each keystroke that changed an item's text.
:- dynamic([user:item_text/2, user:item_under/2, user:item_link/3, user:item_tag/2],
           [incremental(true)]).
:- dynamic(outline_ref/3).
%   Filled by server.pl once it is loaded: the predicates that are not the
%   user's facts.
:- dynamic(server_predicate/1).
:- table node/2 as (incremental, shared).

node(Id, V) :-
    node_def(Id, Def),
    count(Id),
    eval(Def, V).

count(Id) :- eval_key(Id, K), flag(K, N, N + 1).
eval_key(Id, K) :- format(atom(K), "node_evals_~w", [Id]).

%!  node_evals(+Id, -N) is det.
%   How many times node Id has been evaluated.
node_evals(Id, N) :- eval_key(Id, K), flag(K, N, N).

eval(constraint(_Name, Vars, Body), V) :-
    compiled(Body, Compiled),
    findall(Vars-Prov, proved(Compiled, Prov, _), V0),
    sort(V0, V).
eval(query(Vars, Goal), V) :-
    findall(Vars, beliefs(Goal), V0),
    sort(V0, V).
%   A layer of a view: each solution's mark, with the seqs of the beliefs
%   it rests on, through rules (crates/memex/src/view.rs).
eval(layer(Mark, Goal), V) :-
    findall(Mark-Seqs, (prove(Goal, P), sort(P, Seqs)), V0),
    sort(V0, V).

%   Each prover below also gives the times of its proof, W: each goal of
%   a conjunction holds at a time the others share (times_shared/3), and a
%   rule's conclusion at the times of its body, which holds_at/2 of the
%   conclusion gives (docs/design.md § Rules over time).

%   Prove a goal from beliefs, collecting the seqs of the facts used,
%   looking through rules to the facts under them.
prove(G, P) :- prove(G, P, _).

prove((A, B), P, W) :- !, prove_after([[]], (A, B), P, W).
prove(during(T), [], [[T]]) :- !, ground(T).
prove(G, [], [[]]) :- builtin(G), !, safe_call(G).
prove(G, [], [[]]) :- primitive(G), !, call(G).
prove(G, [S], W) :- fact_ref(S, G, _), fact_times(G, belief, W).
prove(G, [S], [[]]) :- outline_fact(G, S).
prove(G, P, W) :- fact_ref(_, rule_def(_, G, B), _), prove(B, P, W).
prove(holds_at(F, T), P, [[]]) :- fact_ref(_, rule_def(_, F, B), _), prove(B, P, W), time_in(W, T).

%   A constraint's body, compiled once for an evaluation, not once for
%   each solution: each built-in is found, and vetted (vet/1), before the
%   first solution, b(G); a literal that is not a built-in is f(G). A
%   built-in that cannot be vetted before it runs, as one that holds a
%   variable goal, and a literal that is a variable, are left to holds_all/3
%   at each solution, d(G), as before. A built-in's safety rests on its
%   name and arity alone (safe_builtin/2), so binding its arguments cannot
%   make it unsafe. With a rule over 10,000 dates, finding and vetting
%   built-ins at each solution took about a third of the rule's time.
compiled(G, d(G)) :- var(G), !.
compiled((A, B), and(CA, CB)) :- !, compiled(A, CA), compiled(B, CB).
compiled(G, p(G)) :- primitive(G), !.
compiled(G, C) :- builtin(G), !,
    (   catch(vet(G), _, fail) -> C = b(G) ; C = d(G) ).
compiled(G, f(G)).

proved(and(A, B), P, W) :- !, proved_after([[]], and(A, B), P, W).
proved(p(during(T)), [], [[T]]) :- !, ground(T).
proved(p(G), [], [[]]) :- !, call(G).
proved(b(G), [], [[]]) :- !, control(G).
proved(d(G), P, W) :- !, holds_all(G, P, W).
proved(f(G), [Who], W) :- holds(G, Who), source_times(Who, W).
proved(f(G), P, W) :- fact_ref(_, rule_def(_, G, B), _), holds_all(B, P, W).
proved(f(holds_at(F, T)), P, [[]]) :- concluded_at(F, T, P).

%   A literal holds as a belief, or as some source's claim.
holds_all((A, B), P, W) :- !, holds_all_after([[]], (A, B), P, W).
holds_all(during(T), [], [[T]]) :- !, ground(T).
holds_all(G, [], [[]]) :- builtin(G), !, safe_call(G).
holds_all(G, [], [[]]) :- primitive(G), !, call(G).
holds_all(G, [Who], W) :- holds(G, Who), source_times(Who, W).
%   Through a rule, a solution rests on the facts under it (and their
%   sources), not on the rule: those are what the user would change.
holds_all(G, P, W) :- fact_ref(_, rule_def(_, G, B), _), holds_all(B, P, W).
holds_all(holds_at(F, T), P, [[]]) :- concluded_at(F, T, P).

%   Each goal of a conjunction is proved at the times that the goals
%   before it leave, W0, as each prover proves it; a negation holds at
%   those of them at which its goal has no proof (docs/design.md § More
%   of time). A negation first in a body is read at every time.
prove_after(W0, (A, B), P, W) :- !,
    prove_after(W0, A, P1, W1), prove_after(W1, B, P2, W), append(P1, P2, P).
prove_after(W0, \+ G, [], W) :- !, vet(\+ G), unproved_at(G, W0, W).
prove_after(W0, G, P, W) :- prove(G, P, WG), times_shared(W0, WG, W).

proved_after(W0, and(A, B), P, W) :- !,
    proved_after(W0, A, P1, W1), proved_after(W1, B, P2, W), append(P1, P2, P).
proved_after(W0, b(\+ G), [], W) :- !, unproved_at(G, W0, W).
proved_after(W0, C, P, W) :- proved(C, P, WC), times_shared(W0, WC, W).

holds_all_after(W0, (A, B), P, W) :- !,
    holds_all_after(W0, A, P1, W1), holds_all_after(W1, B, P2, W), append(P1, P2, P).
holds_all_after(W0, \+ G, [], W) :- !, vet(\+ G), unproved_at(G, W0, W).
holds_all_after(W0, G, P, W) :- holds_all(G, P, WG), times_shared(W0, WG, W).

%   The ways of W0 at which G has no proof, from beliefs, as a negation
%   is proved; fails if there are none.
unproved_at(G, W0, W) :-
    findall(M, ( member(M, W0), \+ ( prove(G, _, WG), times_shared([M], WG, _) ) ), W),
    W \== [].

%   A rule concludes F at time T, from the facts P, as holds_all/3 proves.
concluded_at(F, T, P) :- fact_ref(_, rule_def(_, F, B), _), holds_all(B, P, W), time_in(W, T).

%   Provenance names the fact too: belief(Seq, Fact), claim(Source, Seq,
%   Fact). A Wikidata claim is derived from the imported subset, through the
%   user's links (same_as) and property mappings (wd_property).
holds(G, belief(S, G)) :- fact_ref(S, G, _).
holds(G, belief(S, G)) :- outline_fact(G, S).
holds(G, claim(Src, S, G)) :- fact_ref(S, claims(Src, G), _).
holds(G, claim("Wikidata", S, G)) :- wd_import(S, _), wd_claim(G).

%   The times a fact holds at, as its own source states them: a belief
%   at the times the user holds, a claim at those its source claims.
source_times(belief(_, G), W) :- fact_times(G, belief, W).
source_times(claim(Src, _, G), W) :- fact_times(G, claim(Src), W).

%   A goal holds as the user's beliefs: a proof, as prove/3 proves it,
%   whose seqs are not wanted.
beliefs(G) :- prove(G, _, _).

%   The reasoner's own predicates that a body may call, as it calls a
%   built-in: the times of facts (docs/design.md § Time), and during(T),
%   which holds at T alone (§ More of time) and which each prover proves
%   itself. Each is called as it is, never planted as a fact.
primitive(G) :- callable(G), functor(G, N, A), memberchk(N/A, [coincide/2, latest/1, during/1]).

%!  coincide(+F, +G) is semidet.
%   F and G may hold at one time (docs/design.md § Time): one of them has
%   no time, or some time of F and some time of G are not apart. A time is
%   one that the user holds or a source claims, so a claimed time counts,
%   as a negation in a body, proved from beliefs alone, could not; or one
%   at which a rule concludes the fact.
coincide(F, G) :-
    findall(T, time_of(F, T), TF),
    findall(T, time_of(G, T), TG),
    times_coincide(TF, TG).

time_of(F, T) :- stated_time(F, _, T).
time_of(F, T) :- concluded_at(F, T, _).

%   Two lists of times may share one: either is empty (a timeless fact),
%   or some two of them are not apart.
times_coincide([], _) :- !.
times_coincide(_, []) :- !.
times_coincide(TF, TG) :- member(T1, TF), member(T2, TG), \+ times_apart(T1, T2), !.

%!  latest(+F) is semidet.
%   F holds at a time, and no fact of its slot (its name and each
%   argument but its last: the lead of one well) holds at a time known to
%   be later (docs/design.md § Time): "the latest lead of Well-3". Read
%   from beliefs, as a question is answered. Years, months of a year,
%   days, minutes and seconds are ordered; a month with no year, and
%   past, are not, so a reading of March and one of June are each the
%   latest. Spans are ordered as years are.
latest(F) :-
    slot(F, S),
    beliefs(holds_at(F, T)),
    \+ ( beliefs(holds_at(S, T2)), time_before(T, T2) ),
    !.

%   A fact with its last argument left open.
slot(F, S) :-
    compound(F),
    F =.. [N|Args],
    append(Init, [_], Args),
    append(Init, [_], Open),
    S =.. [N|Open].

%   A time known to end before another begins: one whose run of seconds
%   ends before the other's starts.
time_before(T1, T2) :- time_run(T1, _, E1), time_run(T2, S2, _), E1 =< S2.

		 /*******************************
		 *        TIMES OF PROOFS       *
		 *******************************/

%   The times of a proof (docs/design.md § Rules over time): the ways its
%   facts may hold at once, each a sorted list of times that hold
%   together; [] holds at every time, so a proof of timeless facts has
%   the times [[]].

%!  times_shared(+W1, +W2, -W) is semidet.
%   The times two proofs share: each way of one that meets a way of the
%   other. Fails if none meets, as when all their times are apart.
times_shared([[]], W, W) :- !.
times_shared(W, [[]], W) :- !.
times_shared(W1, W2, W) :-
    findall(M, (member(M1, W1), member(M2, W2), meet(M1, M2, M)), W0),
    sort(W0, W),
    W \== [].

%   Two ways meet in the narrowest times that lie within both: the times
%   in the overlap of their runs of seconds, a day within its month of no
%   year, any time within past. A year and a month (March of which
%   year?) are kept as the two. They do not meet if any two of their
%   times are apart.
meet(M1, M2, M) :-
    append(M1, M2, All),
    \+ ( member(T1, All), member(T2, All), times_apart(T1, T2) ),
    partition(has_run, All, Runs, Others),
    overlap(Runs, Overlap),
    append(Overlap, Others, Times),
    exclude(narrowed(Times), Times, M0),
    sort(M0, M).

has_run(T) :- time_run(T, _, _).

%   The overlap of times with runs of seconds, none apart: no time, or one.
overlap([], []).
overlap([T0|Ts], [T]) :- foldl(overlap_of, Ts, T0, T).

%   The overlap of two times whose runs overlap: one of them if its run is
%   the overlap, else the span from the later start until the earlier end.
overlap_of(A, B, T) :-
    time_run(A, Sa, Ea), time_run(B, Sb, Eb),
    S is max(Sa, Sb), E is min(Ea, Eb),
    (   include([X]>>time_run(X, S, E), [A, B], Same), Same \== []
    ->  min_member(T, Same)
    ;   time_ends(A, Fa, Ua), time_ends(B, Fb, Ub),
        ( Sa >= Sb -> From = Fa ; From = Fb ),
        ( Ea =< Eb -> Until = Ua ; Until = Ub ),
        normal_time(span(From, Until), T)
    ).

%   A time that another time of the list lies within.
narrowed(All, T) :- member(N, All), N \== T, within(N, T), !.

within(T, Month) :- time_month(T, K), calendar_month(Month, K).
within(T, past) :- T \== past.

%   A time of times W: each time of each way.
time_in(W, T) :- member(M, W), member(T, M).

%   The times of fact F that Who states (belief, or claim(Source)), each
%   a way of its own; [[]] if Who states none.
fact_times(F, Who, W) :-
    findall([T], stated_time(F, Who, T), W0),
    (   W0 == [] -> W = [[]] ; sort(W0, W) ).

stated_time(F, Who, T) :- term_hash(F, K), time_ref(K, F, T, Who).

%!  index_time(+Fact) is det.
%!  unindex_time(+Fact) is det.
%   The server keeps each time the user holds or a source claims in
%   time_ref(Key, Fact, Time, Who), by a hash of the fact, as it stores
%   and erases the fact: found among every fact, a fact's times took
%   0.5 ms each with 20,000 timed facts, since an index on an argument
%   does not reach inside compounds of different functors (measured).
index_time(Fact) :- ( time_entry(Fact, E) -> assertz(E) ; true ).

unindex_time(Fact) :-
    (   time_entry(Fact, E),
        copy_term(E, Held),
        clause(Held, true, Ref),
        Held =@= E
    ->  erase(Ref)
    ;   true
    ).

time_entry(holds_at(F, T), time_ref(K, F, T, belief)) :- term_hash(F, K).
time_entry(claims(Src, holds_at(F, T)), time_ref(K, F, T, claim(Src))) :- term_hash(F, K).

%   A fact the memex states of the outline, with the item it is of, read
%   through its own predicate, so that a table that reads it depends on
%   that predicate alone.
outline_fact(G, S) :- outline_goal(G), user:G, outline_ref(S, G, _).

%   A goal of one of the outline's predicates.
outline_goal(G) :- callable(G), functor(G, N, A), outline_predicate(N/A).

builtin(G) :- predicate_property(system:G, built_in).

		 /*******************************
		 *     WHAT A DEFINITION MAY CALL *
		 *******************************/

%   A constraint's body, a derived value's goal and a rule's body are read
%   by the reasoner, so they must only read: built-ins are called, and
%   shell/1, open/3, assertz/1 and halt/0 are built-ins too. A built-in is
%   called only if it is on the list below (comparison, arithmetic, type
%   tests, term, atom and string operations, sorting), or is negation,
%   disjunction, if-then-else, findall/3,4 or forall/2 whose subgoals all
%   pass the same test. Inside those, a goal that is not a built-in must be
%   one of the user's fact predicates, not one of this server's own.

%!  safe_call(:Goal) is nondet.
%   Goal, if vet/1 allows it; else a permission error naming what is not
%   allowed. Negation, disjunction, if-then-else, findall and forall are
%   interpreted here, their subgoals proved by beliefs/1, so a rule works
%   inside them as it does outside (calling a rule's head directly would
%   find no such predicate: rules are rule_def facts).
safe_call(G) :- vet(G), control(G).

control((C -> T ; E)) :- !, ( beliefs(C) -> beliefs(T) ; beliefs(E) ).
control((C *-> T ; E)) :- !, ( beliefs(C) *-> beliefs(T) ; beliefs(E) ).
control((A ; B)) :- !, ( beliefs(A) ; beliefs(B) ).
control((C -> T)) :- !, ( beliefs(C) -> beliefs(T) ).
control((C *-> T)) :- !, ( beliefs(C) *-> beliefs(T) ).
control(\+ A) :- !, \+ beliefs(A).
control(findall(T, G, L)) :- !, findall(T, beliefs(G), L).
control(findall(T, G, L, R)) :- !, findall(T, beliefs(G), L, R).
control(forall(C, A)) :- !, forall(beliefs(C), beliefs(A)).
control(G) :- call(G).

%   The planted check tests a constraint against planted facts alone, not
%   against the world's beliefs: it calls built-ins directly, and proves
%   the goals inside a construct from the planted facts, as control/1
%   proves them from beliefs.
planted_call(Fs, G) :- vet(G), planted_control(G, Fs).

planted_control((C -> T ; E), Fs) :- !,
    ( planted_holds(C, Fs) -> planted_holds(T, Fs) ; planted_holds(E, Fs) ).
planted_control((C *-> T ; E), Fs) :- !,
    ( planted_holds(C, Fs) *-> planted_holds(T, Fs) ; planted_holds(E, Fs) ).
planted_control((A ; B), Fs) :- !, ( planted_holds(A, Fs) ; planted_holds(B, Fs) ).
planted_control((C -> T), Fs) :- !, ( planted_holds(C, Fs) -> planted_holds(T, Fs) ).
planted_control((C *-> T), Fs) :- !, ( planted_holds(C, Fs) *-> planted_holds(T, Fs) ).
planted_control(\+ A, Fs) :- !, \+ planted_holds(A, Fs).
planted_control(findall(T, G, L), Fs) :- !, findall(T, planted_holds(G, Fs), L).
planted_control(findall(T, G, L, R), Fs) :- !, findall(T, planted_holds(G, Fs), L, R).
planted_control(forall(C, A), Fs) :- !, forall(planted_holds(C, Fs), planted_holds(A, Fs)).
planted_control(G, _) :- call(G).

%!  vet(+Goal) is det.
%   Throw error(permission_error(call, not_allowed, What), _) unless Goal
%   may be called by the reasoner.
vet(G) :- var(G), !, not_allowed(variable_goal).
vet((A, B)) :- !, vet(A), vet(B).
vet((A ; B)) :- !, vet(A), vet(B).
vet((A -> B)) :- !, vet(A), vet(B).
vet((A *-> B)) :- !, vet(A), vet(B).
vet(\+ A) :- !, vet(A).
vet(findall(_, G, _)) :- !, vet(G).
vet(findall(_, G, _, _)) :- !, vet(G).
vet(forall(C, A)) :- !, vet(C), vet(A).
vet(G) :- primitive(G), !.
vet(G) :- builtin(G), !, functor(G, N, A), ( safe_builtin(N, A) -> true ; not_allowed(N/A) ).
vet(G) :- callable(G), \+ own_predicate(G), !.
vet(G) :- callable(G), !, functor(G, N, A), not_allowed(N/A).
vet(G) :- not_allowed(G).

not_allowed(What) :- throw(error(permission_error(call, not_allowed, What), _)).

%   A predicate this server's files define (node/2, load_wikidata/2,
%   fact_ref/3, ...) or a library's: not the user's facts. The outline's
%   predicates are declared here, but are read as the user's facts are.
own_predicate(G) :- outline_goal(G), !, fail.
own_predicate(G) :- functor(G, N, A), server_predicate(N/A), !.
own_predicate(G) :- predicate_property(user:G, file(_)), !.
own_predicate(G) :- predicate_property(user:G, imported_from(_)).

%!  check_rule(+Head, +Body) is det.
%   For the memex, before it keeps a rule Head :- Body: the body may only
%   call what a definition may (vet/1); the head is not a built-in or one
%   of this server's predicates; every variable of the head is bound by the
%   body (else the rule would answer with unbound values); and the rule is
%   not recursive, directly or through other rules, as rules are proved by
%   plain recursion, which would not end.
check_rule(Head, Body) :-
    vet(Body),
    (   callable(Head), \+ builtin(Head), \+ own_predicate(Head)
    ->  true
    ;   functor(Head, N, A), not_allowed(N/A)
    ),
    term_variables(Head, HVs), term_variables(Body, BVs),
    (   member(V, HVs), \+ ( member(W, BVs), W == V )
    ->  throw(error(domain_error(head_variable_bound_by_body, V), _))
    ;   true
    ),
    functor(Head, N, A),
    (   reaches(Body, N/A, [])
    ->  throw(error(permission_error(define, recursive_rule, N/A), _))
    ;   true
    ).

%   Body calls N/A, itself or through the rules of what it calls.
reaches(Body, PI, Seen) :-
    body_literal(Body, L),
    callable(L),
    functor(L, LN, LA),
    (   LN/LA == PI
    ->  true
    ;   \+ memberchk(LN/LA, Seen),
        functor(H, LN, LA),
        fact_ref(_, rule_def(_, H, B), _),
        reaches(B, PI, [LN/LA|Seen])
    ),
    !.

body_literal(B, _) :- var(B), !, fail.
body_literal((A, B), L) :- !, ( body_literal(A, L) ; body_literal(B, L) ).
body_literal((A ; B), L) :- !, ( body_literal(A, L) ; body_literal(B, L) ).
body_literal((A -> B), L) :- !, ( body_literal(A, L) ; body_literal(B, L) ).
body_literal((A *-> B), L) :- !, ( body_literal(A, L) ; body_literal(B, L) ).
body_literal(\+ A, L) :- !, body_literal(A, L).
body_literal(findall(_, G, _), L) :- !, body_literal(G, L).
body_literal(findall(_, G, _, _), L) :- !, body_literal(G, L).
body_literal(forall(C, A), L) :- !, ( body_literal(C, L) ; body_literal(A, L) ).
body_literal(L, L).

%!  check_definition(+Body) is det.
%   For the memex, before it keeps a constraint or derived value: vet/1,
%   so a refused definition never enters the journal.
check_definition(Body) :- vet(Body).

safe_builtin(N, A) :- safe_builtin_(N, A), !.
safe_builtin_(=, 2).      safe_builtin_(\=, 2).     safe_builtin_(==, 2).
safe_builtin_(\==, 2).    safe_builtin_(@<, 2).      safe_builtin_(@>, 2).
safe_builtin_(@=<, 2).    safe_builtin_(@>=, 2).     safe_builtin_(compare, 3).
safe_builtin_(=@=, 2).    safe_builtin_(\=@=, 2).
safe_builtin_(is, 2).     safe_builtin_(=:=, 2).     safe_builtin_(=\=, 2).
safe_builtin_(<, 2).      safe_builtin_(>, 2).       safe_builtin_(=<, 2).
safe_builtin_(>=, 2).     safe_builtin_(succ, 2).    safe_builtin_(plus, 3).
safe_builtin_(between, 3).
safe_builtin_(true, 0).   safe_builtin_(fail, 0).    safe_builtin_(false, 0).
safe_builtin_(var, 1).    safe_builtin_(nonvar, 1).  safe_builtin_(atom, 1).
safe_builtin_(number, 1). safe_builtin_(integer, 1). safe_builtin_(float, 1).
safe_builtin_(string, 1). safe_builtin_(atomic, 1).  safe_builtin_(compound, 1).
safe_builtin_(callable, 1). safe_builtin_(is_list, 1). safe_builtin_(ground, 1).
safe_builtin_(functor, 3). safe_builtin_(arg, 3).    safe_builtin_(=.., 2).
safe_builtin_(copy_term, 2).
safe_builtin_(atom_length, 2). safe_builtin_(atom_concat, 3). safe_builtin_(sub_atom, 5).
safe_builtin_(atom_chars, 2).  safe_builtin_(atom_codes, 2).  safe_builtin_(char_code, 2).
safe_builtin_(atom_number, 2). safe_builtin_(atom_string, 2). safe_builtin_(number_codes, 2).
safe_builtin_(number_string, 2). safe_builtin_(upcase_atom, 2). safe_builtin_(downcase_atom, 2).
safe_builtin_(atomic_list_concat, 2). safe_builtin_(atomic_list_concat, 3).
safe_builtin_(string_concat, 3). safe_builtin_(string_length, 2). safe_builtin_(sub_string, 5).
safe_builtin_(string_chars, 2). safe_builtin_(string_codes, 2). safe_builtin_(string_code, 3).
safe_builtin_(string_lower, 2). safe_builtin_(string_upper, 2). safe_builtin_(split_string, 4).
safe_builtin_(length, 2). safe_builtin_(msort, 2). safe_builtin_(sort, 2).
safe_builtin_(sort, 4).   safe_builtin_(keysort, 2). safe_builtin_(memberchk, 2).

%!  plant_check(+Vars, +Body, -Result) is det.
%   Try a constraint against a planted violation (docs/design.md § Testing
%   claims, last row): give its variables distinct integers (1..N, then
%   -N..-1, 0..N-1, -(N-1)..0 and -1, 1, -2, 2, ...), in every order
%   until the built-ins hold, then values near the body's own numbers
%   (near_numbers); plant the other literals as facts, and run the
%   constraint over them. Result is fires(Planted) or broken(Why).
plant_check(Vars, Body, Result) :-
    copy_term(Vars-Body, _-B),
    term_variables(B, Vs),
    length(Vs, N),
    (   N > 7
    ->  Result = broken(too_many_variables(N))
    ;   M is N - 1, Lo is -N, Hi is -1, Lo1 is -M,
        range(1, N, Pos), range(Lo, Hi, Neg), range(0, M, Zero), range(Lo1, 0, NegZero),
        findall(V, (between(1, N, K), V is (K + 1) // 2 * (-1) ** K), Alt),
        % Distinct values from 1 up first; then negative ones, ranges
        % holding zero, and alternating signs (-1, 1, -2, 2, ...), for
        % bodies such as L < 0, X =< 0, or A < 0, B > 0.
        (   member(Ns, [Pos, Neg, Zero, NegZero, Alt]),
            permutation(Ns, P),
            planted(Vs-B, P, Facts)
        ->  Result = fires(Facts)
        ;   near_numbers(B, N, P),
            planted(Vs-B, P, Facts)
        ->  Result = fires(Facts)
        ;   Result = broken(no_planted_values_make_the_body_true)
        )
    ).

%   The body with these values for its variables holds, on the facts it
%   plants.
planted(Vs-B, P, Facts) :-
    copy_term(Vs-B, P-Ground),
    literals(Ground, Facts, Builtins),
    maplist(planted_call(Facts), Builtins),
    planted_holds(Ground, Facts).

%   Values for N variables near the numbers the body holds: each number,
%   one less and one more, beside 1..N; not distinct, so that a limit such
%   as R > 1000 or R =:= 1200 can be true. Tried only while there are at
%   most 200 000 ways, so a large body cannot stall the memex.
near_numbers(B, N, P) :-
    findall(V, (sub_term(K, B), number(K), member(D, [-1, 0, 1]), V is K + D), Near),
    Near \== [],
    range(1, N, Small),
    append(Near, Small, All),
    sort(All, Pool),
    length(Pool, Size),
    Size ** N =< 200000,
    length(P, N),
    maplist([V]>>member(V, Pool), P).

%   The integers from L to H; none when H is below L, as for a body with
%   no variables, which is planted as it stands.
range(L, H, Xs) :- ( L =< H -> numlist(L, H, Xs) ; Xs = [] ).

literals((A, B), F, Bs) :- !,
    literals(A, F1, B1), literals(B, F2, B2),
    append(F1, F2, F), append(B1, B2, Bs).
literals(G, [], []) :- primitive(G), !.
literals(G, [], [G]) :- builtin(G), !.
literals(G, [G], []).

%   Run the body with the planted facts as the only beliefs.
planted_holds((A, B), Fs) :- !, planted_holds(A, Fs), planted_holds(B, Fs).
planted_holds(coincide(F, G), Fs) :- !,
    findall(T, member(holds_at(F, T), Fs), TF),
    findall(T, member(holds_at(G, T), Fs), TG),
    times_coincide(TF, TG).
planted_holds(latest(_), _) :- !.
planted_holds(during(_), _) :- !.
planted_holds(G, Fs) :- builtin(G), !, planted_call(Fs, G).
planted_holds(G, Fs) :- member(G, Fs).


		 /*******************************
		 *          WIKIDATA            *
		 *******************************/

%   A subset of Wikidata, loaded from a file of facts made by the wikidata
%   tool: wd(Item, Property, Value), wd_label(Entity, Label) and
%   wd_constraint(Property, Kind). One import at a time.
:- dynamic([wd/3, wd_label/2, wd_constraint/2, wd_import/2], [incremental(true)]).

load_wikidata(File, Seq) :-
    unload_wikidata,
    read_wikidata(File, assertz),
    assertz(wd_import(Seq, File)).

%!  check_wikidata(+File) is det.
%   Read File as load_wikidata/2 would, keeping nothing; throw on the first
%   term that is not a Wikidata fact. The memex calls it before it writes
%   an import, so a file it could not load never enters the journal.
check_wikidata(File) :-
    read_wikidata(File, [_]>>true).

read_wikidata(File, Keep) :-
    setup_call_cleanup(open(File, read, In, [encoding(utf8)]),
                       read_terms(In, Keep),
                       close(In)).

read_terms(In, Keep) :-
    read_term(In, T, []),
    (   T == end_of_file
    ->  true
    ;   (   wikidata_fact(T)
        ->  call(Keep, T)
        ;   numbervars(T, 0, _),
            format(string(S), "~W", [T, [max_depth(6), numbervars(true), quoted(true)]]),
            throw(error(domain_error(wikidata_fact, S), _))
        ),
        read_terms(In, Keep)
    ).

%   The facts the wikidata tool writes, and only those: ground, with an
%   item or property atom, and a value that is an atom, a number, a string
%   or date(Y, M, D) of integers.
wikidata_fact(wd(Q, P, V)) :- atom(Q), atom(P), wikidata_value(V).
wikidata_fact(wd_label(E, L)) :- atom(E), string(L).
wikidata_fact(wd_constraint(P, K)) :- atom(P), atom(K).

wikidata_value(V) :- atom(V), !.
wikidata_value(V) :- number(V), !.
wikidata_value(V) :- string(V), !.
wikidata_value(date(Y, M, D)) :- integer(Y), integer(M), integer(D).

unload_wikidata :-
    retractall(wd(_,_,_)), retractall(wd_label(_,_)),
    retractall(wd_constraint(_,_)), retractall(wd_import(_,_)).

%   A user predicate mapped to a Wikidata property: P(E, Y) holds per
%   Wikidata when E is the same as item Q and Q's property has value Y
%   (for a date, its year).
wd_claim(G) :-
    G =.. [Pred, E, Y],
    fact_ref(_, wd_property(Pred, P), _),
    fact_ref(_, same_as(E, Q), _),
    wd(Q, P, V),
    wd_value(V, Y).

wd_value(date(Y, _, _), Y) :- !.
wd_value(V, V).

		 /*******************************
		 *         SUGGESTIONS          *
		 *******************************/

%!  suggestion(-S) is nondet.
%   Suggestions without a model (docs/translator.md § Suggesting facts,
%   rules and constraints): S is suggestion(Kind, Facts, Evidence, Score),
%   Facts what adopting it adds, Evidence a string.

:- discontiguous wikidata_suggestion/1.

%   Suggestions by where their evidence comes from: Wikidata's statements,
%   the user's beliefs, or the user's outline.
suggestion(S) :- wikidata_suggestion(S).
suggestion(S) :- belief_suggestion(S).

wikidata_suggestion(suggestion(link, [same_as(E, Q)], Ev, Score)) :-
    \+ \+ wd_label(_, _),                 % no import: no entity to look at
    entity_name(E, Name),
    \+ fact_ref(_, same_as(E, _), _),
    split_string(Name, " _'", " _'", Words0),
    include([W0]>>(string_length(W0, N0), N0 >= 3), Words0, Words),
    string_lower(Name, LName),
    wd_label(Q, L),
    string_lower(L, LL),
    (   LL == LName -> Match = 5                         % the whole name
    ;   member(W, Words), string_lower(W, LL) -> Match = 1   % one word of it
    ),
    aggregate_all(count, (wd(Q, _, date(_, _, _))), Dated),
    (   fact_ref(_, F, _), F =.. [_, E, Y], integer(Y), wd(Q, _, date(Y2, _, _)), abs(Y - Y2) =< 5
    ->  Near = 10 ; Near = 0
    ),
    Score is Match + Dated + Near,
    (   Near > 0 -> NearText = "; Wikidata dates it within five years of yours" ; NearText = "" ),
    format(string(Ev), "the label “~w” of ~w names ~w~w", [L, Q, Name, NearText]).

wikidata_suggestion(suggestion(mapping, [wd_property(Pred, P)], Ev, 5)) :-
    fact_ref(_, same_as(E, Q), _),
    fact_ref(_, F, _), F =.. [Pred, E, Y], integer(Y),
    \+ memberchk(Pred, [same_as, wd_property, label, node_def, rule_def, claims]),
    \+ fact_ref(_, wd_property(Pred, _), _),
    wd(Q, P, date(Y2, _, _)),
    property_name(P, PN),
    format(string(Ev), "~w’s ~w (~w) is ~w; your ~w gives ~w", [Q, PN, P, Y2, Pred, Y]).

wikidata_suggestion(suggestion(constraint(Name, [E, A, B], Body), [], Ev, 4)) :-
    fact_ref(_, wd_property(Pred, P), _),
    wd_constraint(P, single_value),
    G1 =.. [Pred, E, A], G2 =.. [Pred, E, B],
    Body = (G1, G2, A \= B),
    \+ ( fact_ref(_, node_def(_, constraint(_, _, B0)), _), B0 =@= Body ),
    property_name(P, PN),
    format(string(Name), "one ~w per entity (Wikidata ~w)", [Pred, P]),
    format(string(Ev), "Wikidata gives ~w (~w) a single-value constraint", [P, PN]).

belief_suggestion(suggestion(rule(Head, Body), [], Ev, Score)) :-
    user_binary(P), user_binary(Q), P \== Q,
    B =.. [P, X, Y], H =.. [Q, X, Y],
    aggregate_all(count, (beliefs(B)), NB), NB >= 2,
    aggregate_all(count, (beliefs(B), beliefs(H)), Support), Support >= 2,
    Conf is Support / NB, Conf >= 0.8,
    \+ ( fact_ref(_, rule_def(_, H0, B0), _), H0-B0 =@= H-B ),
    Exceptions is NB - Support,
    Head = H, Body = B,
    Score is Support,
    plural(Exceptions, Pl),
    format(string(Ev), "support ~w, confidence ~2f, ~w exception~w", [Support, Conf, Exceptions, Pl]).

plural(1, "") :- !.
plural(_, "s").

%   A reference for the claims about entity E: a work in the store whose
%   main subject is E's item, or that works in the store cite. The memex
%   turns E into the items that state facts about it.
wikidata_suggestion(suggestion(reference(E, Work), [], Ev, Score)) :-
    fact_ref(_, same_as(E, Q), _),
    \+ wd(Q, 'P31', 'Q13442814'),
    in_store_work(Work, QW),
    (   wd(QW, 'P921', Q) -> S1 = 3, Why = "its main subject is the same item" ; S1 = 0, Why = "" ),
    aggregate_all(count, (in_store_work(_, Q2), wd(Q2, 'P2860', QW)), Cited),
    Score is S1 + Cited,
    S1 > 0,
    plural(Cited, Pl),
    format(string(Ev), "~w (~w); cited by ~w work~w in the store", [Why, QW, Cited, Pl]).

%   A work in the store: an entity the user linked to an item of Wikidata
%   that is a scholarly article. Only these are ever suggested as references.
in_store_work(W, QW) :-
    fact_ref(_, same_as(W, QW), _),
    wd(QW, 'P31', 'Q13442814').

%   Each user predicate of two arguments, once.
user_binary(P) :-
    setof(P0, user_binary_(P0), Ps),
    member(P, Ps).
%   The server asserts each fact in the user module too, so the user's
%   predicates are those defined there that are not the server's: asking
%   for them reads no fact, where scanning fact_ref/3 read every one.
user_binary_(P) :-
    current_predicate(user:P/2),
    \+ server_predicate(P/2),
    \+ memberchk(P, [same_as, wd_property, label, node_def, rule_def, claims, cites]),
    \+ outline_predicate(P/2),
    functor(F, P, 2),
    \+ \+ fact_ref(_, F, _).

%   The predicates the memex states of the outline (crates/memex/src/
%   world.rs), not of what the user believes: goals may read them, but no
%   rule is mined from them.
outline_predicate(item_text/2).
outline_predicate(item_under/2).
outline_predicate(item_link/3).
outline_predicate(item_tag/2).

entity_name(E, Name) :-
    fact_ref(_, F, _), compound(F), F =.. [P, E | _], atom(E),
    \+ memberchk(P, [same_as, wd_property, label, node_def, rule_def, claims]),
    (   fact_ref(_, label(E, L), _) -> Name = L ; atom_string(E, Name) ).

property_name(P, Name) :- ( wd_label(P, L) -> Name = L ; Name = P ).

%!  suggestions(-L) is det.
%   Every suggestion, each once, best evidence first.
suggestions(L) :-
    findall(S, suggestion(S), L0),
    variants_once(L0, L1),
    sort(4, @>=, L1, L).

%   Keep one of each set of suggestions equal up to renaming variables.
variants_once(L0, L) :-
    findall(K-S, (member(S, L0), copy_term(S, K), numbervars(K, 0, _)), KS),
    sort(1, @<, KS, Unique),
    pairs_values(Unique, L).
