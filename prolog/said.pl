:- encoding(utf8).
/** <module> The time a source says a thing

"Council says in 2023 that the lead of Well-3 is 9." is not ACE: APE
stops at "2023" (docs/design.md § More of time, When a claim was said).
The time phrase between the verb of saying and "that" is taken out, and
the verb is given the conditions APE gives the same phrase in "Someone
says something in 2023.", so the reader reads it with the one grammar it
reads every time phrase with. APE is unchanged.
*/

:- module(said, [saying_verb/1, said_time/7]).

:- use_module(ace, [ace_drs/4]).
:- use_module(ape(lexicon/lexicon_interface), [tv_finsg/2]).
:- use_module(library(lists)).
:- use_module(library(apply)).

%!  saying_verb(?Lemma:atom) is nondet.
%   A verb by which a source states something.
saying_verb(Lemma) :- member(Lemma, [say, claim, state, believe, report]).

%!  said_time(+Sentence:string, +Echo:list, +T:integer, -Cut:string, -V:integer, -E, -Times:list) is semidet.
%   Sentence, at whose token T APE stops, with the time phrase after a
%   verb of saying and before "that" taken out: Cut. Echo is the
%   sentence's tokens as APE echoes them, numbered as the DRS numbers
%   them. V is the verb's token: the last verb of saying before T with a
%   preposition after it, as APE stops after "says in" ("Council says in
%   <> 2023 that"), or at the "that" after the phrase ("Lab-2 reports on
%   2023 - 3 - 15 <> that"). Times are the conditions APE gives the phrase
%   on a verb E of saying. Fails unless APE reads the phrase as phrases
%   on the verb and nothing more.
said_time(Sentence, Echo, T, Cut, V, E, Times) :-
    findall(V0, ( nth1(V0, Echo, Form), saying_form(Form),
                  P is V0 + 1, P < T, nth1(P, Echo, Pr), preposition(Pr) ), Vs),
    last(Vs, V),
    length(Upto, V), append(Upto, _, Echo),
    include(saying_form, Upto, Forms),
    length(Forms, J),
    split_string(Sentence, " ", "", Tokens),
    nth_saying(J, Tokens, Before, Verb, [Preposition|Rest]),
    preposition(Preposition),
    append(Middle, ["that"|After], Rest),
    !,
    atomic_list_concat([Preposition|Middle], ' ', Phrase),
    phrase_times(Phrase, E, Times),
    append([Before, [Verb, "that"], After], Kept),
    atomic_list_concat(Kept, ' ', A),
    atom_string(A, Cut).

preposition(P) :- memberchk(P, ["in", "on", "from", "until", "before", "after"]).

%   Tokens split at their Jth verb of saying.
nth_saying(J, Tokens, Before, Verb, After) :-
    append(Before, [Verb|After], Tokens),
    saying_form(Verb),
    include(saying_form, Before, Earlier),
    length(Earlier, J0),
    J =:= J0 + 1,
    !.

saying_form(Verb) :-
    atom_string(Form, Verb),
    tv_finsg(Form, Lemma),
    saying_verb(Lemma),
    !.

%   The conditions APE gives a phrase on the verb of "Someone says
%   something", if they are all phrases on that verb.
phrase_times(Phrase, E, Times) :-
    format(string(Probe), "Someone says something ~w.", [Phrase]),
    ace_drs(Probe, _, drs(_, Conds0), _),
    nonvar(Conds0),
    maplist([C-_, C]>>true, Conds0, Conds),
    memberchk(predicate(E, say, _, _), Conds),
    include(on_verb(E), Conds, Times),
    length(Conds, N),
    length(Times, K),
    N =:= K + 3.

on_verb(E, modifier_pp(E0, _, _)) :- E0 == E.
