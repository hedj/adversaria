:- encoding(utf8).
/** <module> The memex's Prolog side: the query protocol over standard I/O

Run as a child process of the memex: swipl prolog/server.pl
It reads messages on standard input and writes them on standard output
(docs/design.md § Query protocol). Each query runs in its own engine, so it
computes an answer only when NEXT asks for one.

| Message        | Body                          | Reply                              |
| QUERY          | the goal                      | none; DONE 1 if it cannot start    |
| NEXT           | n                             | up to n ANSWERs; DONE 0 when none are left |
| CANCEL         | nothing                       | DONE 2                             |
| ASSERT/RETRACT | the fact, its journal seq     | DONE 0, or DONE 1 and the error    |
| ATOM           | a name, as a string BLOB      | ATOM_IS: the number and the name   |

DONE carries a status: 0 no more answers (or done), 1 error and the error
term, 2 cancelled. A garbled header kills the server (exit status 1). Before any message that uses an atom new to the client,
the server sends ATOM_IS for it, with the same request number.
*/

:- use_module(protocol).
:- use_module(library(lists)).

:- dynamic query_engine/2.       % Req, Engine
% fact_ref/3 (Seq, Fact, ClauseRef) is declared incremental in dataflow.pl,
% so tabled nodes that read it are recomputed when it changes.
:- consult(dataflow).

%   Every predicate the user module has once the server is loaded is the
%   server's or a library's, never the user's facts (see storable/1).
:- forall(current_predicate(user:PI), assertz(server_predicate(PI))).

:- initialization(main, main).

main :-
    current_output(Out),
    set_stream(Out, type(binary)),
    set_stream(user_input, type(binary)),
    % Goals that print must not write into the protocol: send them to stderr.
    set_stream(user_error, alias(user_output)),
    set_output(user_error),
    nb_setval(protocol_out, Out),
    serve(user_input, Out).

%   A clean end of input ends the server with status 0. A garbled or cut
%   header means the stream is out of step and no later message can be
%   trusted, so the server dies: it says why and exits with status 1. A
%   well-framed request with a bad body only gets an error reply.
serve(In, Out) :-
    (   catch(read_message(In, Type, Req, Body), E, die(E))
    ->  catch(request(Type, Req, Body, Out), E2, reply_error(Out, Req, E2)),
        serve(In, Out)
    ;   true
    ).

die(E) :-
    format(user_error, "prolog/server.pl: dying on a garbled message: ~q~n", [E]),
    halt(1).

%   One request, handled with no choice point left, so serve/2's
%   recursion is a last call; a type or body handle/4 has no clause for is
%   refused.
request(Type, Req, Body, Out) :-
    (   handle(Type, Req, Body, Out) -> true ; throw(protocol_error(not_a_request(Type))) ).

handle(query, Req, Body, _) :-
    cells_terms(Body, Terms, Vars),
    (   Terms = [Goal] -> true ; throw(protocol_error(query_needs_one_goal)) ),
    (   query_engine(Req, _) -> throw(protocol_error(request_in_use(Req))) ; true ),
    engine_create(Vars, user:Goal, E),
    assertz(query_engine(Req, E)).
handle(next, Req, Body, Out) :-
    cells_terms(Body, [N], []),
    (   integer(N), N >= 0 -> true ; throw(protocol_error(next_needs_count)) ),
    (   query_engine(Req, E) -> true ; throw(protocol_error(unknown_request(Req))) ),
    next_answers(N, Req, E, Out).
handle(cancel, Req, _, Out) :-
    (   retract(query_engine(Req, E)) -> engine_destroy(E) ; throw(protocol_error(unknown_request(Req))) ),
    done(Out, Req, 2).
handle(assert, Req, Body, Out) :-
    cells_terms(Body, [Fact, Seq], _),
    store_fact(Fact, Seq),
    done(Out, Req, 0).
handle(retract, Req, Body, Out) :-
    cells_terms(Body, [Fact, Seq], _),
    erase_fact(Fact, Seq),
    done(Out, Req, 0).
handle(atom, Req, Body, Out) :-
    cells_terms(Body, [Name0], []),
    (   string(Name0) -> atom_string(Name, Name0) ; throw(protocol_error(atom_needs_string)) ),
    reply_atom(Out, Req, Name).

%   Store a fact the memex states, by its entry's number (an outline
%   fact's is its item's).
store_fact(Fact, Seq) :-
    fact_seq(Fact, Seq),
    declare(Fact),
    assertz(user:Fact, Ref),
    ref_of(Fact, Seq, Fact, Ref, Kept),
    assertz(Kept),
    index_time(Fact).

%   Erase a fact the memex stated, by its entry's number.
erase_fact(Fact, Seq) :-
    fact_seq(Fact, Seq),
    ref_of(Fact, Seq, F, Ref, Kept),
    (   call(Kept), F =@= Fact
    ->  erase(Ref), retract(Kept), unindex_time(Fact)
    ;   throw(protocol_error(no_such_fact(Seq)))
    ).

%   Where a fact's clause is kept, by its entry's number: an outline
%   fact's in outline_ref/3, any other's in fact_ref/3 (dataflow.pl).
ref_of(Fact, Seq, F, Ref, outline_ref(Seq, F, Ref)) :- outline_goal(Fact), !.
ref_of(_, Seq, F, Ref, fact_ref(Seq, F, Ref)).

%   An atom's number, numbered now if it is new, sent to the memex.
reply_atom(Out, Req, Name) :-
    intern(Name, No, _),
    atom_is(Out, Req, Name, No).

%!  memex_fact(?Seq, ?Fact) is nondet.
%   The facts the memex added, in the order it added them, but the
%   outline's, which are in outline_ref/3.
memex_fact(Seq, Fact) :- fact_ref(Seq, Fact, _).

fact_seq(Fact, Seq) :-
    (   callable(Fact) -> true ; throw(protocol_error(fact_not_callable)) ),
    (   storable(Fact) -> true ; functor(Fact, N, A), throw(protocol_error(reserved(N/A))) ),
    (   integer(Seq), Seq >= 1 -> true ; throw(protocol_error(seq_not_positive)) ).

%   A fact may be stored if it is a plain fact of the user's own: not a
%   clause (Head :- Body would be a rule, run when Head is called), not
%   module-qualified, and not of a predicate this server, a library or the
%   system defines (fact_ref/3, wd/3, append/3, ...). The memex writes two
%   kinds of the server's own: node_def/2, as definitions arrive as facts,
%   and dataflow.pl's vet/1 decides what they may call; and the outline's
%   predicates, which dataflow.pl declares so that a goal may read them
%   before any is stated.
storable(F) :- F = node_def(_, _), !.
storable(F) :- outline_goal(F), !.
storable(F) :- functor(F, N, A), memberchk(N/A, [(:-)/2, (:-)/1, (?-)/1, (-->)/2, (:)/2]), !, fail.
storable(F) :- functor(F, N, A), server_predicate(N/A), !, fail.
storable(F) :-
    (   predicate_property(user:F, defined)
    ->  predicate_property(user:F, dynamic),
        \+ predicate_property(user:F, file(_)),
        \+ predicate_property(user:F, imported_from(_))
    ;   true
    ).

%   A fact's predicate is dynamic and incremental, so tabled queries over it
%   are recomputed when it changes (docs/design.md § Dataflow).
declare(Fact) :-
    functor(Fact, N, A),
    (   current_predicate(user:N/A) -> true ; dynamic([user:N/A], [incremental(true)]) ).

%   Up to N answers. A query that ends, or whose answer cannot be found,
%   encoded or sent (one too long for a message), is finished, so its
%   engine is not left behind.
next_answers(0, _, _, _) :- !.
next_answers(N, Req, E, Out) :-
    (   catch(send_answer(E, Req, Out), Err, (finish(Req, E), throw(Err)))
    ->  N1 is N - 1,
        next_answers(N1, Req, E, Out)
    ;   finish(Req, E),
        done(Out, Req, 0)
    ).

send_answer(E, Req, Out) :-
    engine_next(E, Vals),
    terms_cells(Vals, Cells, _, New),
    announce(Out, Req, New),
    send(Out, answer, Req, Cells).

finish(Req, E) :-
    retractall(query_engine(Req, _)),
    engine_destroy(E).

announce(Out, Req, Names) :-
    forall(member(Name, Names), ( intern(Name, No, _), atom_is(Out, Req, Name, No) )).

atom_is(Out, Req, Name, No) :-
    atom_string(Name, S),
    terms_cells([S], [Blob|Rest], _, _),
    Cell is (2 << 29) \/ No,
    send(Out, atom_is, Req, [Cell, Blob|Rest]).

send(Out, Type, Req, Body) :- write_message(Out, Type, Req, Body).

%   An error goes back as DONE 1 with the error term. A term that cannot be
%   encoded (it holds a stream, say), or is too long for a message, goes
%   back as its printed text, cut short where it nests deep or long.
reply_error(Out, Req, E) :-
    (   catch(terms_cells([E], Cells, _, New), _, fail), length(Cells, N), N < 0xfff0
    ->  true
    ;   format(string(S), "~W", [E, [quoted(true), max_depth(20)]]),
        terms_cells([S], Cells, _, New)
    ),
    announce(Out, Req, New),
    status_cell(1, Status),
    send(Out, done, Req, [Status|Cells]).

%   DONE's status is an INT cell: 0 done, 1 error, 2 cancelled.
done(Out, Req, Status) :-
    status_cell(Status, C),
    send(Out, done, Req, [C]).

status_cell(K, C) :- C is (1 << 29) \/ K.
