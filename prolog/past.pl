:- encoding(utf8).
/** <module> The simple past, read as the present at a past time

ACE has only the present tense (docs/design.md § Time, The past tense). A
text in the simple past is respelled, a verb at a time, as the present:
each past form APE stops at is given the present forms of its verb, the
singular first, and kept if APE then reads further. The reader then gives
each fact a respelled verb states the time past. APE is unchanged.

The same loop takes out a time phrase between a verb of saying and
"that" (said.pl), where APE also stops, as one text may need both: in
"Council said in 2023 that the lead of Well-3 was 18." APE stops at
"said", then at "2023", then at "was".

A past form is a verb's in one of three ways: an irregular past below
(the common English irregular verbs, recalled; the tests check that each
is a verb of the lexicon); a past participle of the lexicon (tv_pp/2),
which is the simple past of every regular verb and of many irregular
ones ("found", "made", "said"); or a regular past (-ed, -d, -ied, or a
doubled consonant and -ed) of a verb of the lexicon.
*/

:- module(past, [respelled/4, present_forms/3]).

:- use_module(ace, [ace_drs/4]).
:- use_module(said, [said_time/7]).
:- use_module(ape(lexicon/lexicon_interface),
              [iv_finsg/2, iv_infpl/2, tv_finsg/2, tv_infpl/2, tv_pp/2,
               dv_finsg/3, dv_infpl/3]).
:- use_module(library(lists)).
:- use_module(library(apply)).

%!  respelled(+Text:string, +Messages, -Respelled:string, -Marks:list) is semidet.
%   Text, not ACE, with Messages APE gave for it, respelled where APE
%   stops until APE reads it; Marks the verbs respelled, each
%   Sentence/Token-Lemma for a past form and Sentence/Token-said(E,
%   Times) for a verb of saying whose time phrase was taken out, the
%   token as APE numbers it in its sentence, which the DRS gives each
%   condition. Fails if APE still does not read it, or nothing was
%   respelled. Each text tried is parsed once.
respelled(Text, Messages, Respelled, Marks) :-
    stopped(Messages, State),
    respell(Text, State, 10, [], Respelled, Marks),
    Marks \== [].

respell(Text, read, _, Marks, Text, Marks) :- !.
respell(Text, stopped(S-T, Word, Echo), N, Marks0, Respelled, Marks) :-
    N > 0,
    respelled_at(Text, S-T, Word, Echo, Next, Mark, Passed),
    state(Next, State),
    further(State, Passed),
    !,
    N1 is N - 1,
    respell(Next, State, N1, [Mark|Marks0], Respelled, Marks).

%   The text respelled where APE stops, the mark, and the place APE must
%   then read past: a past form as each present form of its verb, read
%   past the form; or the time phrase of a verb of saying before the
%   stop taken out, which marks that verb, read past its "that", as the
%   tokens after the phrase are then numbered lower.
respelled_at(Text, S-T, Word, _, Next, Mark, S-T) :-
    present_forms(Word, Lemma, Forms),
    member(Form, Forms),
    respelled_word(Text, S, Word, Form, Next),
    marked_verb(Word, Lemma, Text, S-T, Mark).
respelled_at(Text, S-T, _, Echo, Next, S/V-said(E, Times), S-That) :-
    sentences(Text, Sentences),
    nth1(S, Sentences, Sentence),
    said_time(Sentence, Echo, T, Cut, V, E, Times),
    That is V + 1,
    sentence_replaced(Sentences, S, Cut, Next).

%   The verb a respelled past form at token T marks: its own, or, for
%   "did", the verb after "did not", two tokens on: "did not swim" is
%   "does not swim" in the past.
marked_verb(did, _, Text, S-T, S/V-Verb) :- !,
    V is T + 2,
    sentences(Text, Sentences),
    nth1(S, Sentences, Sentence),
    split_string(Sentence, " ", ".,?!;:", Tokens),
    append(_, ["did", "not", Word|_], Tokens),
    !,
    atom_string(Infinitive, Word),
    infinitive(Infinitive, Verb).
marked_verb(_, Verb, _, S-T, S/T-Verb).

infinitive(I, L) :- ( iv_infpl(I, L) ; tv_infpl(I, L) ; dv_infpl(I, L, _) ), !.

%   What APE makes of a text: read, or stopped(Sentence-Token, Word,
%   Echo) at the word where it stops, Echo the sentence's tokens as APE
%   echoes them.
state(Text, State) :-
    ace_drs(Text, P, _, Ms),
    (   nonvar(P) -> State = read ; stopped(Ms, State) ).

stopped(Ms, stopped(S-T, Word, Echo)) :-
    memberchk(message(error, sentence, S, T, Value, _), Ms),
    sub_string(Value, B, _, _, "<> "),
    B1 is B + 3,
    sub_string(Value, B1, _, 0, After),
    split_string(After, " ", ".?!,", [Word0|_]),
    atom_string(Word, Word0),
    split_string(Value, " ", "", Tokens),
    exclude(==("<>"), Tokens, Echo).

%   APE reads the text, or stops later in it than at S0-T0.
further(read, _).
further(stopped(S-T, _, _), S0-T0) :- ( S > S0 ; S =:= S0, T > T0 ), !.

%   The text with the first whole word Word of its Sth sentence respelled.
respelled_word(Text, S, Word, Form, Respelled) :-
    sentences(Text, Sentences),
    nth1(S, Sentences, Sentence),
    atom_string(Word, W),
    atom_string(Form, F),
    split_string(Sentence, " ", "", Tokens),
    append(Before, [Token|After], Tokens),
    token_word(Token, W, Rest),
    !,
    string_concat(F, Rest, New),
    append(Before, [New|After], NewTokens),
    atomic_list_concat(NewTokens, ' ', NewSentence),
    sentence_replaced(Sentences, S, NewSentence, Respelled).

%   The text of Sentences with the Sth replaced by New.
sentence_replaced(Sentences, S, New, Text) :-
    nth1(S, Sentences, _, Others),
    nth1(S, List, New, Others),
    atomic_list_concat(List, '', A),
    atom_string(A, Text).

%   A token that is Word, with what follows it (a full stop, a comma).
token_word(Token, Word, Rest) :-
    string_concat(Word, Rest, Token),
    ( Rest == "" ; sub_string(Rest, 0, 1, _, C), sub_string(".,?!;:", _, 1, _, C) ).

%   A text's sentences, each with the spaces after it, so that they join
%   back to the text: a sentence ends with ., ? or ! before a space or the
%   end, as APE counts them (2.5 is no end).
sentences(Text, Sentences) :-
    string_chars(Text, Cs),
    sentence_chars(Cs, Css),
    maplist([C, S]>>string_chars(S, C), Css, Sentences).

sentence_chars([], []) :- !.
sentence_chars(Cs, [S|Ss]) :-
    (   append(Before, [E|Rest0], Cs), memberchk(E, ['.', '?', '!']),
        ( Rest0 == [] ; Rest0 = [W|_], char_type(W, space) )
    ->  spaces(Rest0, Sp, Rest),
        append(Before, [E|Sp], S)
    ;   S = Cs, Rest = []
    ),
    !,
    sentence_chars(Rest, Ss).

spaces([C|Cs], [C|Sp], Rest) :- char_type(C, space), !, spaces(Cs, Sp, Rest).
spaces(Cs, [], Cs).

%!  present_forms(+Past:atom, -Lemma:atom, -Forms:list) is semidet.
%   The verb a past form is the past of, and its present forms, the
%   singular first: was is [is], were [are], had [has, have], did [does,
%   do]. "Did not swim" with no time of its own is not read, as no
%   negation in the past is (docs/design.md § Reading controlled
%   English, Not), so it does not say that Nemo never swims.
present_forms(was, be, [is]) :- !.
present_forms(were, be, [are]) :- !.
present_forms(did, do, [does, do]) :- !.
present_forms(Past, Lemma, Forms) :-
    past_of(Past, Lemma),
    findall(F, present(Lemma, F), Fs),
    list_to_set(Fs, Forms),
    Forms \== [],
    !.

past_of(Past, Lemma) :- irregular(Past, Lemma).
past_of(Past, Lemma) :- tv_pp(Past, Lemma).
past_of(Past, Lemma) :- regular(Past, Lemma), verb(Lemma).

%   A regular past and the lemma it may be of.
regular(Past, Lemma) :- atom_concat(Lemma, d, Past), atom_concat(_, e, Lemma).
regular(Past, Lemma) :- atom_concat(Lemma, ed, Past).
regular(Past, Lemma) :- atom_concat(Stem, ied, Past), atom_concat(Stem, y, Lemma).
regular(Past, Lemma) :-
    atom_concat(Doubled, ed, Past),
    atom_length(Doubled, L), L >= 3,
    sub_atom(Doubled, _, 2, 0, Two), sub_atom(Two, 0, 1, _, C), sub_atom(Two, 1, 1, _, C),
    sub_atom(Doubled, 0, _, 1, Lemma).

verb(L) :- ( iv_infpl(_, L) ; tv_infpl(_, L) ; dv_infpl(_, L, _) ), !.

%   A verb's present forms: the third person singular, then the plural.
present(L, F) :- ( iv_finsg(F, L) ; tv_finsg(F, L) ; dv_finsg(F, L, _) ).
present(L, F) :- ( iv_infpl(F, L) ; tv_infpl(F, L) ; dv_infpl(F, L, _) ).

%   Common English irregular verbs whose simple past is not their past
%   participle, or which the lexicon has as intransitive only (recalled).
irregular(arose, arise).
irregular(began, begin).    irregular(bit, bite).       irregular(blew, blow).
irregular(broke, break).    irregular(came, come).      irregular(chose, choose).
irregular(drank, drink).    irregular(drew, draw).      irregular(drove, drive).
irregular(ate, eat).        irregular(fell, fall).      irregular(flew, fly).
irregular(forbade, forbid). irregular(forgot, forget).  irregular(forgave, forgive).
irregular(froze, freeze).   irregular(gave, give).      irregular(went, go).
irregular(grew, grow).      irregular(hid, hide).       irregular(knew, know).
irregular(lay, lie).        irregular(rode, ride).      irregular(rang, ring).
irregular(rose, rise).      irregular(ran, run).        irregular(saw, see).
irregular(shook, shake).    irregular(showed, show).    irregular(sang, sing).
irregular(sank, sink).      irregular(sat, sit).        irregular(slept, sleep).
irregular(spoke, speak).    irregular(sprang, spring).  irregular(stood, stand).
irregular(stole, steal).    irregular(swore, swear).
irregular(swam, swim).      irregular(took, take).      irregular(tore, tear).
irregular(threw, throw).    irregular(understood, understand). irregular(woke, wake).
irregular(wore, wear).      irregular(wove, weave).     irregular(wrote, write).
irregular(withdrew, withdraw). irregular(undertook, undertake). irregular(overcame, overcome).
irregular(mistook, mistake). irregular(foresaw, foresee). irregular(left, leave).
irregular(met, meet).       irregular(led, lead).       irregular(fought, fight).
irregular(thought, think).  irregular(brought, bring).  irregular(bought, buy).
irregular(caught, catch).   irregular(taught, teach).   irregular(sought, seek).
irregular(felt, feel).      irregular(kept, keep).      irregular(held, hold).
irregular(told, tell).      irregular(sold, sell).      irregular(found, find).
irregular(made, make).      irregular(paid, pay).       irregular(said, say).
irregular(sent, send).      irregular(spent, spend).    irregular(built, build).
irregular(lost, lose).      irregular(meant, mean).     irregular(won, win).
irregular(stuck, stick).    irregular(struck, strike).  irregular(hung, hang).
