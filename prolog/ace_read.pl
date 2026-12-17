:- encoding(utf8).
/** <module> Reading controlled English as the notebook's statements

ace_read/2 reads a text of ACE, through APE's logical form (its DRS),
as the statements the memex keeps: facts, claims, rules and constraints
(docs/design.md, § Reading controlled English). A text it cannot read
whole is not read at all: every condition of the DRS must be used.

A discourse referent stands for its value. A noun phrase is a goal on
it: "the date of X" is date(X, R), and "the income", with no owner, is
box(income, R) when R stands for a value (it is a number, a
sum or a variable, or it is compared); otherwise R is a thing and the
noun its kind: "Nemo is a fish" is fish(nemo). "is" makes two values
one: R = 1988, or, for a sum, R is A + B. So a fact, a rule's body and a constraint's body come
from one mapping:

| ACE | Read as |
| The date of Buran-flight is 1988. | fact(date(buran_flight, 1988)) |
| The income is 2000. | fact(box(income, 2000)) |
| Buran is a:reusable. | fact(reusable(buran)) |
| Nemo is a fish. | fact(fish(nemo)) |
| Every fish is an animal. | rule(animal(X), fish(X)) |
| Buran-flight follows Energia-launch. | fact(follow(buran_flight, energia_launch)) |
| Talk-notes says that S. | claim("Talk-notes", F) for each fact F of S |
| Talk-notes says in 2023 that S. | the same, each F with no time of its own claimed at 2023, and fact(said_at("Talk-notes", F, 2023)) |
| If C then the rest is X - Y. | rule(rest(R), (C, R is X - Y)) |
| If C then X + Y =< Z. | constraint((C, \+ X + Y =< Z)) |
| If C then it is false that S. | constraint((C, S)) |
| It is false that S. | constraint(S) |
| No fish is a bird. | constraint((fish(X), bird(X))) |
| Nothing has more than 1 date. | constraint((date(E, A), date(E, B), A \== B)) |
| Nothing has more than 1 value. | constraint((box(B, X), box(B, Y), X \== Y)) |
| The lead of Well-3 is 18 in March. | fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), march)) |
| What is an animal? (Who swims? Which animals swim? Which things are animals?) | question(X, animal(X)) |
| Is Nemo an animal? (Does Nemo swim?) | question(none, animal(nemo)) |

A rule's value has a name of its own: "If C then the rest is X - Y" is a
rule for rest(R), not for box(rest, R), as a rule may not read
what it defines. So "the rest" is rest(R) wherever a rule defines rest,
in the world (the names the memex gives) or in the same text.

A proper name is an entity: its letters in lower case, its hyphens made
underscores (Buran-flight is buran_flight), as the notebook's names are;
a name the notebook gives (ace.rs, lexicon_of) comes back as it is.
*/

:- module(ace_read, [ace_read/2, ace_read/3, ace_read/4, ace_read_text/3, ace_read_text/4]).

:- use_module(ace, [ace_drs/4]).
:- use_module(calendar, [calendar_month/2, time_run/3, time_ends/3, times_apart/2]).
:- use_module(past, [respelled/4]).
:- use_module(said, [saying_verb/1]).
:- use_module(now, [dated_text/4, text_days/3]).
:- use_module(clock, [clocked_text/3]).
:- use_module(ape(lexicon/lexicon_interface), [noun_pl/3]).
:- use_module(library(apply)).
:- use_module(library(lists)).
:- use_module(library(pairs), [pairs_values/2]).
:- use_module(library(terms), [mapsubterms/3]).

%!  ace_read(+Text:string, -Result) is det.
%   Result is read(Paraphrase, Statements, Messages) when Text is ACE
%   and reads whole as statements; unread(Paraphrase, Why, Messages) when
%   it is ACE but is not read, Why being undated (it is in the past where
%   the notebook reads no time, and names no date: "The lead of Well-3 was
%   not 18"), unnamed (it states something of a thing with no name: "A
%   fish is an animal" is one fish, unnamed) or unstated (some of it is
%   nothing the notebook states); and
%   not_ace(Messages) when it is not ACE. Statements are fact(F),
%   claim(Source, F), rule(Head, Body) and constraint(Body), their
%   variables numbered ('$VAR'(0), ...): the query protocol sends no
%   variable a query did not have.
ace_read(Text, Result) :-
    ace_read(Text, words([], []), Result).

%!  ace_read(+Text:string, +Words, -Result) is det.
%   As ace_read/2, with the world's words: words(Rules, Boxes), Rules the
%   names of its rules of one argument ("the N", for N one of them, is
%   N(R), not box(N, R)) and Boxes the names of its boxes ("What is the
%   N?", for N one of them, asks for box(N, R), not N(R)). It reads no
%   day: "now" is not read, and the past is past.
ace_read(Text, Words, Result) :-
    ace_read(Text, Words, none, Result).

%!  ace_read(+Text:string, +Words, +Day, -Result) is det.
%   As ace_read/3, read with the day each word was written (docs/design.md
%   § Granules of time): Day is date(Y, M, D) or today (the computer's
%   local date) for every word, days(Runs) for each run of characters
%   (now.pl, text_days/3), or none. "Now", "today", a weekday, a month
%   and a clock time with no day take the day their own words were
%   written, and a fact in the past holds before the latest day of the
%   text, span(open, Day) (§ More of time, Now).
ace_read(Text, Words, Asked, Result) :-
    text_days(Asked, Text, Days),
    read_on(Days, Text, Words, Read),
    dated_past(Days, Read, Result).

%   What a text reads as with the days of its characters, its times
%   respelled for APE (now.pl, clock.pl). A text that is not ACE either
%   way is told in its own words: APE's messages echo the text as
%   written, not as respelled.
read_on(Days, Text, Words, Read) :-
    dated_text(Text, Days, Dated, DatedDays),
    clocked_text(Dated, DatedDays, Respelled),
    read_text(Respelled, Words, Read0),
    (   Read0 = not_ace(_), Respelled \== Text, read_text(Text, Words, not_ace(Ms))
    ->  Read = not_ace(Ms)
    ;   Read = Read0
    ).

%   What a text reads as, on no day.
read_text(Text, Words, Result) :-
    parsed(Text, Paraphrase, Drs, Messages),
    (   var(Paraphrase)
    ->  Result = not_ace(Messages)
    ;   plain(Drs, drs(_, Conditions)),
        statements(Conditions, Read)
    ->  ruled(Words, Read, Statements),
        numbervars(Statements, 0, _),
        Result = read(Paraphrase, Statements, Messages)
    ;   why_unread(Drs, Why),
        Result = unread(Paraphrase, Why, Messages)
    ).

%   A reading with the days of its characters, each fact in the past held
%   before the latest of them; with no days, or nothing read, as it is.
%   The statements are mapped before they meet Result, as mapsubterms/3
%   copies a term it is given unchanged where its goal fails.
dated_past(Days, read(P, Statements0, Ms), Result) :-
    Days \== none,
    max_member(Day, Days),
    !,
    mapsubterms(before_day(Day), Statements0, Statements),
    Result = read(P, Statements, Ms).
dated_past(_, Result, Result).

before_day(Day, G, holds_at(F, span(open, Day))) :-
    nonvar(G), G = holds_at(F, T), T == past.

%   What APE makes of a text. A question APE rejects is tried once more
%   with each plural after "are" made singular: ACE has no plural there,
%   and "Which things are animals?" asks what "Which things are an
%   animal?" does, as each thing asked of must be one. A statement is
%   not tried again: "Nemo and Dory are an animal" would say they are one
%   animal together. A text in the simple past is tried as the present,
%   each verb respelled marked past (past.pl, docs/design.md § Time), and
%   a time of saying APE stops at is taken out and given to its verb
%   (said.pl).
parsed(Text, Paraphrase, Drs, Messages) :-
    ace_drs(Text, P0, D0, M0),
    (   var(P0),
        singular_question(Text, Singular),
        ace_drs(Singular, P1, D1, M1),
        nonvar(P1)
    ->  Paraphrase = P1, Drs = D1, Messages = M1
    ;   var(P0),
        respelled(Text, M0, Present, Marks),
        ace_drs(Present, P1, D1, M1),
        nonvar(P1),
        marked(D1, Marks, Marked)
    ->  Paraphrase = P1, Drs = Marked, Messages = M1
    ;   Paraphrase = P0, Drs = D0, Messages = M0
    ).

%   The DRS with a condition past(E) after each verb respelled from the
%   past, Sentence/Token-Lemma, unless the verb has a time phrase of its
%   own; at any depth, so that a past where the reader reads no time (a
%   rule, a question) leaves the text unread. A verb that says what a
%   source says has no past: the past of the saying is not the time it
%   states (§ Time). After a verb of saying whose time phrase was taken
%   out, Sentence/Token-said(E, Times), the phrase's conditions on it.
%   Fails if a marked verb is found nowhere, which would read the past
%   as the present, or a claim with no time of saying.
marked(Drs, Marks, Marked) :-
    exclude(saying, Marks, Kept),
    mark_drs(Drs, Kept, Marked, [], Used),
    forall(member(M, Kept), memberchk(M, Used)).

saying(_-Verb) :- saying_verb(Verb).

mark_drs(drs(Refs, Conds0), Marks, drs(Refs, Conds), Used0, Used) :-
    flatten(Conds0, Flat),
    foldl(mark_condition(Marks, Flat), Flat, Parts, Used0, Used),
    append(Parts, Conds).

%   A condition with its sub-DRSs marked, and past(E) after it if it is a
%   respelled verb with no time phrase of its own; with one, its time
%   stands.
mark_condition(Marks, Flat, C0, Parts, Used0, Used) :-
    marked_parts(C0, Marks, C, Used0, Used1),
    (   respelled_verb(C0, Marks, E, S, Mark)
    ->  Used = [Mark|Used1],
        (   member(T-_, Flat), own_time(T, E0), E0 == E
        ->  Parts = [C]
        ;   Parts = [C, past(E)-S/0]
        )
    ;   said_verb(C0, Marks, Times, Mark)
    ->  Used = [Mark|Used1],
        Parts = [C|Times]
    ;   Parts = [C], Used = Used1
    ).

respelled_verb(P-S/T, Marks, E, S, S/T-Verb) :-
    functor(P, predicate, _), arg(1, P, E), arg(2, P, Verb),
    memberchk(S/T-Verb, Marks).

said_verb(P-S/T, Marks, Times, S/T-said(E0, Times0)) :-
    functor(P, predicate, _), arg(1, P, E),
    memberchk(S/T-said(E0, Times0), Marks),
    copy_term(E0-Times0, E-Copied),
    maplist([C, C-S/T]>>true, Copied, Times).

marked_parts(L:D, Marks, L:M, U0, U) :- !, mark_drs(D, Marks, M, U0, U).
marked_parts(A => B, Marks, MA => MB, U0, U) :- !,
    mark_drs(A, Marks, MA, U0, U1), mark_drs(B, Marks, MB, U1, U).
marked_parts(-D, Marks, -M, U0, U) :- !, mark_drs(D, Marks, M, U0, U).
marked_parts(question(D), Marks, question(M), U0, U) :- !, mark_drs(D, Marks, M, U0, U).
marked_parts(C-P, Marks, M-P, U0, U) :- !, marked_parts(C, Marks, M, U0, U).
marked_parts(C, _, C, U, U).

%   A question with each plural noun after "are" made singular, if it
%   has one.
singular_question(Text, Singular) :-
    split_string(Text, " ", " ", Tokens),
    last(Tokens, Last),
    string_concat(_, "?", Last),
    respelled(Tokens, Respelled),
    Respelled \== Tokens,
    atomic_list_concat(Respelled, ' ', Atom),
    atom_string(Atom, Singular).

respelled([], []).
respelled(["are", Plural|Ts], ["are", Article, Word|Rs]) :-
    singular_noun(Plural, Article, Word),
    !,
    respelled(Ts, Rs).
respelled([T|Ts], [T|Rs]) :-
    respelled(Ts, Rs).

%   A plural noun's singular, with its article and the token's trailing
%   question mark, if it has one: "animals?" is "an", "animal?".
singular_noun(Token, Article, Word) :-
    (   string_concat(Core, "?", Token) -> End = "?" ; Core = Token, End = "" ),
    atom_string(Plural, Core),
    noun_pl(Plural, Lemma, _),
    atom_string(Lemma, Sg),
    article(Sg, Article),
    string_concat(Sg, End, Word).

article(Word, "an") :- sub_string(Word, 0, 1, _, First), sub_string("aeiou", _, 1, _, First), !.
article(_, "a").

%!  ace_read_text(+Text:string, +Words, -Result) is det.
%!  ace_read_text(+Text:string, +Words, +Day, -Result) is det.
%   As ace_read/3 and ace_read/4, with each statement as the text of the command the
%   memex runs for it, its terms written as Prolog writes them (quoted,
%   with the brackets their operators need): said(Kind, Text), Kind fact,
%   claim(Source), rule ("Head :- Body"), constraint ("false :- Body") or
%   question (a goal that binds Answer to the answer: the answers, sorted
%   and joined by commas, or yes or no).
ace_read_text(Text, Words, Result) :-
    ace_read_text(Text, Words, none, Result).
ace_read_text(Text, Words, Day, Result) :-
    ace_read(Text, Words, Day, Read),
    (   Read = read(P, Statements, Ms)
    ->  maplist(statement_text, Statements, Texts),
        Result = read(P, Texts, Ms)
    ;   Result = Read
    ).

statement_text(fact(F), said(fact, T)) :- written(F, T).
statement_text(claim(Source, F), said(claim(Source), T)) :- written(F, T).
statement_text(rule(H, B), said(rule, T)) :- written((H :- B), T).
statement_text(constraint(B), said(constraint, T)) :- written((false :- B), T).
statement_text(question(A, G), said(question, T)) :- answering(A, G, Goal), written(Goal, T).

%   The goal that answers a question: for which things, all of them, each
%   by its label if it has one, else as its name is written, sorted and
%   joined by commas, or none; for whether, yes or no. Its new variables are numbered past
%   the question's own.
answering(none, G, (G -> Answer = yes ; Answer = no)) :-
    !,
    Answer = '$VAR'('Answer').
answering(A, G, Goal) :-
    Named = (label(A, L0) -> N = L0 ; atomic(A) -> atom_string(A, N) ; N = A),
    Goal = (findall(N, (G, Named), L), sort(L, S), (S == [] -> Answer = none ; atomic_list_concat(S, ', ', Answer))),
    Answer = '$VAR'('Answer'),
    next_var(G, Next),
    numbervars(L0-N-L-S, Next, _).

%   The number after the highest of a term's numbered variables, so new
%   ones are named after them (A, B, ... then the next letter).
next_var(T, Next) :-
    findall(K, sub_term('$VAR'(K), T), Ks),
    include(integer, Ks, Ns),
    max_list([-1|Ns], Max),
    Next is Max + 1.

written(Term, Text) :-
    format(string(Text), "~W", [Term, [quoted(true), numbervars(true), spacing(next_argument)]]).

%   The statements with each box a rule defines read as the rule's
%   value: the rules of the world, and those the statements make.
ruled(words(Rules, Boxes), Read, Statements) :-
    convlist(rule_name, Read, Made),
    append(Rules, Made, Names),
    maplist(ruled_statement(names(Names, Boxes)), Read, Statements).

ruled_statement(Names, S, RS) :- ruled_kind(S, Names, RS).

ruled_kind(rule(H, B), Names, rule(RH, RB)) :- ruled_head(H, RH), ruled_goals(B, Names, RB).
ruled_kind(constraint(B), Names, constraint(RB)) :- ruled_goals(B, Names, RB).
ruled_kind(fact(F), Names, fact(RF)) :- ruled_goals(F, Names, RF).
ruled_kind(claim(S, F), Names, claim(S, RF)) :- ruled_goals(F, Names, RF).
ruled_kind(question(A, G), Names, question(A, RG)) :- ruled_goals(G, Names, RG).

rule_name(rule(box(N, _), _), N).

ruled_head(box(N, R), H) :- !, H =.. [N, R].
ruled_head(H, H).

%   A goal, or a conjunction of goals, with each box a rule defines read
%   as the rule's value, and each kind that is a box of the world read as
%   the box ("What is the income?" asks for box(income, X)).
ruled_goals(G, Names, RG) :-
    (   var(G)
    ->  RG = G
    ;   G = (A, B)
    ->  RG = (RA, RB), ruled_goals(A, Names, RA), ruled_goals(B, Names, RB)
    ;   G = (\+ A)
    ->  RG = (\+ RA), ruled_goals(A, Names, RA)
    ;   G = holds_at(F, T)
    ->  RG = holds_at(RF, T), ruled_goals(F, Names, RF)
    ;   G = said_at(S, F, T)
    ->  RG = said_at(S, RF, T), ruled_goals(F, Names, RF)
    ;   G = during(_)
    ->  RG = G
    ;   G = box(N, R), atom(N), Names = names(Rules, _), memberchk(N, Rules)
    ->  RG =.. [N, R]
    ;   compound(G), G =.. [N, R], Names = names(Rules, Boxes),
        memberchk(N, Boxes), \+ memberchk(N, Rules)
    ->  RG = box(N, R)
    ;   RG = G
    ).

%   Why a text of ACE is not read: it is in the past and names no date,
%   its top level's goals are all known but speak of a thing with no
%   name, or some of it is nothing the notebook states.
why_unread(Drs, Why) :-
    plain(Drs, drs(_, Conds0)),
    exclude(time_condition, Conds0, Conds),
    (   undated(Conds0)
    ->  Why = undated
    ;   \+ ( member(C, Conds), complex(C) ),
        goals(Conds, Goals),
        \+ ground(Goals)
    ->  Why = unnamed
    ;   Why = unstated
    ).

%   Conditions with a past that names no time where the reader reads
%   none, as in a negation or a rule, that read in the present. "The lead
%   of Well-3 was not 18." is about one reading, so it is not read unless
%   it names that reading's date (the author's decision, 5 December 2026).
undated(Conds) :-
    sub_term(P, Conds), nonvar(P), P = past(_),
    !,
    present(Conds, Present),
    statements(Present, _).

%   Conditions with each past mark taken out, at any depth.
present(Conds0, Conds) :-
    exclude(past_mark, Conds0, Conds1),
    maplist(present_part, Conds1, Conds).

past_mark(past(_)).

present_part(A => B, PA => PB) :- !, present_drs(A, PA), present_drs(B, PB).
present_part(-D, -P) :- !, present_drs(D, P).
present_part(L:D, L:P) :- !, present_drs(D, P).
present_part(question(D), question(P)) :- !, present_drs(D, P).
present_part(C, C).

present_drs(drs(Refs, Conds0), drs(Refs, Conds)) :- present(Conds0, Conds).

%   A DRS without APE's places (Condition-Sentence/Token), with its
%   groups of conditions made one list, and the phrases that start and
%   stop a verb's time joined as one span.
plain(drs(Refs, Conds), drs(Refs, Joined)) :-
    flatten(Conds, Flat),
    maplist(plain_condition, Flat, Plain),
    spans_joined(Plain, Joined).

plain_condition(C-_, P) :- !, plain_condition(C, P).
plain_condition(A => B, PA => PB) :- !, plain(A, PA), plain(B, PB).
plain_condition(-D, -P) :- !, plain(D, P).
plain_condition(L:D, L:P) :- !, plain(D, P).
plain_condition(question(D), question(P)) :- !, plain(D, P).
plain_condition(C, C).

%   The statements a DRS's top level makes: its implications and
%   negations each a rule or a constraint, and the rest facts and claims.
statements(Conditions, Statements) :-
    partition(complex, Conditions, Complex0, Simple0),
    foldl(folded, Complex0, Complex, Simple0, Simple),
    maplist(complex_statement, Complex, Made),
    simple_statements(Simple, Stated),
    append(Made, Stated, Statements),
    Statements \== [].

complex(_ => _).
complex(-_).
complex(question(_)).

%   A negation of a thing named outside it, as APE reads "The lead of
%   Well-3 is not 18" ("There is a lead X1 of Well-3. It is false that
%   the lead X1 is 18."), is read as "It is false that the lead of Well-3
%   is 18" is: the nouns it uses are moved into it. Not where a verb uses
%   them too ("Nemo has a ball and the ball is not red"), as the
%   constraint would then drop what the verb says.
folded(-drs(Refs, Conds), -drs(Refs, Both), Simple0, Simple) :-
    include(noun_condition, Simple0, Nouns),
    term_variables(Conds, Vs),
    nouns_of(Vs, Nouns, Of),
    Of \== [],
    exclude(among(Of), Simple0, Simple),
    term_variables(Of, Used),
    \+ ( member(C, Simple), shares_referent(Used, C) ),
    !,
    append(Of, Conds, Both).
folded(C, C, Simple, Simple).

noun_condition(object(_, _, _, _, _, _)).
noun_condition(relation(_, of, _)).

%   The nouns that share a referent with Vs, or with a noun so found.
nouns_of(Vs, Nouns, Of) :-
    partition(shares_referent(Vs), Nouns, Near, Far),
    (   Near == []
    ->  Of = []
    ;   term_variables(Near, More),
        append(Vs, More, Vs1),
        nouns_of(Vs1, Far, Of1),
        append(Near, Of1, Of)
    ).

shares_referent(Vs, C) :-
    term_variables(C, CVs),
    member(V, CVs), member(W, Vs), V == W,
    !.

among(Cs, C) :- member(X, Cs), X == C, !.

complex_statement(drs(_, If) => drs(_, Then), Statement) :-
    goals(If, Body),
    then_statement(Then, Body, Statement).
complex_statement(question(drs(_, Conds)), question(Answer, Goal)) :-
    asked(Conds, Queries, Asked),
    qualified_goals(Asked, Goals),
    body(Goals, Goal),
    answer(Queries, Goal, Answer).
complex_statement(-drs(_, Conds), constraint(Body)) :-
    goals(Conds, Goals),
    body(Goals, Body).

%   What a question asks: its queries, and the conditions it asks of,
%   each in the singular, with its time asked for, if it asks one.
asked(Conds, Queries, Singular) :-
    partition(query_condition, Conds, Queries0, Asked0),
    asked_times(Queries0, Queries, Asked0, Asked),
    maplist(singular, Asked, Singular).

%   A question's goals, each qualified by a time or by "the latest": a
%   time it names is the time it asks at (docs/design.md § More of time).
qualified_goals(Conds, Goals) :-
    partition(qualifier, Conds, Qualifiers0, Rest),
    maplist(asked_at, Qualifiers0, Qualifiers),
    found_goals(Rest, Qualifiers, Goals).

asked_at(C, during_pp(E, T)) :- body_time(C), !, time_condition(C, E, T).
asked_at(C, C).

%   A question asks what (who, which) one referent is, or, with none,
%   whether its goals hold.
query_condition(query(_, _)).

%   Time in a question (docs/design.md § Time): "When is ...?" asks for
%   the time of the state it asks of, so its answer is that time; a verb
%   in the past with no time of its own asks of a fact at any time.
asked_times([query(E, when)], [query(T, when)], Asked0, [asked_time(E, T)|Asked]) :- !,
    maplist(any_time, Asked0, Asked).
asked_times(Queries, Queries, Asked0, Asked) :-
    maplist(any_time, Asked0, Asked).

any_time(past(E), asked_time(E, _)) :- !.
any_time(C, C).

%   What a question's goals are qualified by: a time, or "the latest".
qualifier(C) :- time_condition(C).
qualifier(property(_, late, sup)).

answer([], _, none).
answer([query(X, _)], Goal, X) :-
    term_variables(Goal, Vs),
    member(V, Vs), V == X, !.

%   In a question, "which animals" asks of the kind, as "which animal"
%   does.
singular(object(R, N, countable, na, geq, 2), object(R, N, countable, na, eq, 1)) :- !.
singular(C, C).

%   What follows from If's goals: a value (a rule), a comparison that
%   must hold, or a state that must not.
then_statement([-drs(_, Inner)], [], constraint((G1, G2, V1 \== V2))) :-
    more_than_one(Inner, N, A),
    !,
    owned(N, A, V1, G1),
    owned(N, A, V2, G2).
then_statement([-drs(_, Conds)], If, constraint(Body)) :-
    !,
    goals(Conds, Not),
    append(If, Not, Goals),
    body(Goals, Body).
then_statement([formula(L, Op, R)], If, constraint(Body)) :-
    !,
    comparison(Op, L, R, Must),
    append(If, [\+ Must], Goals),
    body(Goals, Body).
then_statement(Then, If, rule(Head, Body)) :-
    goals(Then, [Head|Rest]),
    \+ comparison_goal(Head),
    exclude(during_goal, Rest, Sums),
    maplist(arithmetic, Sums),
    append(If, Rest, Goals),
    body(Goals, Body),
    bound_by(Body, Head).

%   What a rule concludes is one goal, the sums that give its value, and
%   its time: "Every fish has a fin" concludes a fin and having it, and is
%   not read.
arithmetic(_ is _).

during_goal(during(_)).

%   Every variable of the head is one the body binds: the rule speaks only
%   of what its condition names.
bound_by(Body, Head) :-
    term_variables(Body, Bound),
    term_variables(Head, Named),
    forall(member(V, Named), ( member(B, Bound), B == V )).

%   The goal of an owner's noun: "the date of X" is date(X, R), and "the
%   value of X" is X's box, box(X, R), so that "Nothing has more than 1
%   value" says that a box holds one value.
owned(value, X, R, box(X, R)) :- !.
owned(N, X, R, G) :- G =.. [N, X, R].

%   "has more than 1 N": a count of N greater than 1 that A has, in
%   either order.
more_than_one(Inner, N, A) :-
    length(Inner, 2),
    member(object(B, N, countable, na, greater, 1), Inner),
    member(predicate(_, have, A, B0), Inner),
    B0 == B.

%   The facts and claims of conditions with no implication or negation:
%   their goals, each ground, and each claim a sub-DRS's facts.
simple_statements(Conds, Statements) :-
    partition(claim_condition(Conds), Conds, Claims, Rest),
    exclude(claimed(Claims), Rest, Own),
    timed_goals(Own, Goals),
    maplist(fact_statement, Goals, Facts),
    maplist(claim_statements(Conds), Claims, Said),
    append([Facts|Said], Statements).

fact_statement(G, fact(G)) :- ground(G).

%   A condition that says a source states something: say, claim, state,
%   believe or report, with a sub-DRS as its object.
claim_condition(Conds, predicate(_, Verb, named(_), Label)) :-
    saying_verb(Verb),
    member(L:_, Conds), L == Label, !.

%   A condition of a claim: what it says, or when it was said.
claimed(Claims, L:_) :-
    member(predicate(_, _, _, Label), Claims), Label == L, !.
claimed(Claims, C) :-
    time_condition(C, E, _),
    member(predicate(E0, _, _, _), Claims), E0 == E, !.

claim_statements(Conds, predicate(E, _, named(Source), Label), Claims) :-
    member(L:drs(_, Said), Conds), L == Label, !,
    atom_string(Source, Text),
    simple_statements(Said, Facts),
    convlist(time_of(E), Conds, Times),
    said_at(Times, Text, Facts, Claims).

time_of(E, C, T) :- time_condition(C, E0, T), E0 == E.

%   A claim's statements: with no time of saying, each fact claimed; said
%   at a time, each fact with no time of its own claimed at that time too,
%   a fact in the past claimed before it, and the user's fact that the
%   source said each at that time (docs/design.md § More of time).
said_at([], Source, Facts, Claims) :- maplist(claim_of(Source), Facts, Claims).
said_at([Time], Source, Facts, Statements) :-
    maplist([fact(G), G]>>true, Facts, Goals),
    maplist(said_goal(Source, Time, Goals), Goals, Parts),
    append(Parts, Statements).

claim_of(Source, fact(F), claim(Source, F)).

said_goal(Source, Time, _, holds_at(F, T0), [claim(Source, holds_at(F, T))]) :- !,
    (   T0 == past -> before_saying(Time, T) ; T = T0 ).
said_goal(Source, Time, Goals, G, Said) :-
    (   member(holds_at(F, _), Goals), F == G
    ->  Own = []
    ;   Own = [claim(Source, holds_at(G, Time))]
    ),
    append([[claim(Source, G)], Own, [fact(said_at(Source, G, Time))]], Said).

%   The time before a saying: up to its start, or, if it has none, its
%   end. A month of no year has no time before it.
before_saying(span(open, Until), span(open, Until)) :- !.
before_saying(span(From, _), span(open, From)) :- !.
before_saying(T, span(open, T)) :- time_run(span(open, T), _, _).

%   The goals of a list of conditions, every condition used. The goals
%   are found while the referents are still variables, so an owner is
%   found by its referent; then each "is" binds its two values. A time
%   phrase on a verb that states a goal is the goal during(T), which holds
%   at T alone (docs/design.md § More of time); a past is not read here.
goals(Conds, Goals) :-
    partition(body_time, Conds, Times, Rest),
    maplist(during_phrase, Times, Durings),
    found_goals(Rest, Durings, Goals).

%   A time phrase that a body reads as the time it holds at: one that
%   names a time, not a past or a time asked for.
body_time(C) :- time_condition(C, _, T), T \== past, C \= asked_time(_, _).

during_phrase(C, during_pp(E, T)) :- time_condition(C, E, T).

%   The goals of a statement's conditions, as goals/2 finds them, and for
%   each time phrase on a verb a holds_at for each goal the verb states
%   (docs/design.md § Time): the goal it makes itself, or, for an "is"
%   that gives a value, each goal of the thing that has it. A time phrase
%   that qualifies no goal is not read.
timed_goals(Conds, Goals) :-
    partition(time_condition, Conds, Times, Rest),
    found_goals(Rest, Times, Goals).

%   The goals of conditions, with the holds_at of each time phrase, found
%   before the "is" binds, so that a goal is found by its referent. Each
%   comparison follows the goals that give its values: APE may name a
%   compared thing after the comparison ("greater than the lead of
%   Well-4"), and a comparison of a value not yet given is an error.
found_goals(Conds, Times, Goals) :-
    partition(binding(Conds), Conds, Bindings, Others),
    used_all(Others),
    convlist(paired_goal(Conds), Others, Pairs),
    maplist(qualified(Conds, Pairs), Times, Timed),
    foldl(bind, Bindings, [], Arithmetic),
    pairs_values(Pairs, Found),
    partition(comparison_goal, Found, Compared, Given),
    append([Given, Arithmetic, Compared|Timed], Goals).

paired_goal(Conds, C, C-G) :- goal(Conds, C, G).

%   The holds_at of each goal a time phrase's verb states, if it states
%   any; in a body, the one goal during(T); or, for "the latest N",
%   latest/1 of each goal of the N.
qualified(_, Pairs, property(C, late, sup), Latest) :- !,
    include(holds_referent(C), Pairs, Stated),
    Stated \== [],
    pairs_values(Stated, Gs),
    maplist(latest_goal, Gs, Latest).
qualified(Conds, Pairs, during_pp(E, T), [during(T)]) :- !,
    stated_goals(Conds, Pairs, E, _).
qualified(Conds, Pairs, Time, Timed) :-
    time_condition(Time, E, T),
    stated_goals(Conds, Pairs, E, Gs),
    maplist(at_time(T), Gs, Timed).

%   The goals that the verb with referent E states; fails if none.
stated_goals(Conds, Pairs, E, Gs) :-
    member(P, Conds), functor(P, predicate, _), arg(1, P, E0), E0 == E,
    !,
    include(stated_by(P), Pairs, Stated),
    Stated \== [],
    pairs_values(Stated, Gs).

%   A goal the verb P states: its own, or one of a thing an "is" relates:
%   the thing it gives a value ("the lead of Well-3 is 18"), or, in a
%   question, the thing asked for ("What is the lead of Well-3?").
stated_by(P, C-_) :- C == P, !.
stated_by(predicate(_, be, S, V), Pair) :-
    (   holds_referent(S, Pair)
    ->  true
    ;   var(V), holds_referent(V, Pair)
    ).

at_time(T, G, holds_at(G, T)).

holds_referent(R, _-G) :- sub_term(X, G), X == R, !.

latest_goal(G, latest(G)).

%   A time phrase, its verb's referent and the time it names: a month (in
%   March), a year of four digits (in 2024) or a month of a year (in
%   2024-03), or a day, a minute or a second as ISO 8601 writes it (on
%   2024-03-15), which APE reads as a subtraction; a clock time on a day
%   reaches the reader as the day with its hour and minute after it (on
%   2024-03-15-12-0, clock.pl).
time_condition(C) :- time_condition(C, _, _).

time_condition(modifier_pp(E, in, V), E, Month) :-
    nonvar(V), V = named(Name),
    downcase_atom(Name, Month), calendar_month(Month, _).
time_condition(modifier_pp(E, in, V), E, T) :- time_point(V, T), \+ on_time(T).
time_condition(modifier_pp(E, on, V), E, T) :- time_point(V, T), on_time(T).
time_condition(span_pp(E, Span), E, Span).
time_condition(past(E), E, past).
time_condition(asked_time(E, T), E, T).

%   A verb's own time: a time phrase, or one that starts or stops it.
own_time(C, E) :- time_condition(C, E, _), !.
own_time(modifier_pp(E, P, V), E) :- span_phrase(modifier_pp(E, P, V)).

%   The conditions with each verb's phrases that start and stop its time
%   (docs/design.md § More of time) made one span_pp(E, span(From,
%   Until)): "from" and "after" start it, "until" and "before" stop it.
%   A verb with two starts or two stops, or whose span is empty, keeps
%   its phrases, which are then not read.
spans_joined(Conds, Joined) :-
    partition(span_phrase, Conds, Phrases, Rest),
    verb_spans(Phrases, Spans),
    append(Rest, Spans, Joined).

span_phrase(modifier_pp(_, P, V)) :-
    memberchk(P, [from, after, until, before]),
    time_point(V, _).

verb_spans([], []).
verb_spans([modifier_pp(E, P, V)|Phrases], Spans) :-
    partition(of_verb(E), Phrases, Same, Others),
    verb_span([modifier_pp(E, P, V)|Same], E, Span),
    verb_spans(Others, Rest),
    append(Span, Rest, Spans).

of_verb(E, modifier_pp(E0, _, _)) :- E0 == E.

verb_span(Phrases, E, [span_pp(E, span(From, Until))]) :-
    include(starts, Phrases, Starts), include(stops, Phrases, Stops),
    one_end(Starts, From), one_end(Stops, Until),
    time_run(span(From, Until), S, End), S < End,
    !.
verb_span(Phrases, _, Phrases).

starts(modifier_pp(_, P, _)) :- memberchk(P, [from, after]).
stops(modifier_pp(_, P, _)) :- memberchk(P, [until, before]).

one_end([], open).
one_end([modifier_pp(_, P, V)], End) :- time_point(V, T), span_end(P, T, End).

%   Where a phrase puts its end: "after" a time at the time's end.
span_end(after, T, End) :- !, time_ends(T, _, End).
span_end(_, T, T).

%   A year of four digits; or a month of a year, a day, a minute or a
%   second, its fields joined by hyphens, which APE reads as a chain of
%   subtractions: 2024-03, 2024-03-15, 2024-03-15-12-0 and
%   2024-03-15-12-0-30.
time_point(V, T) :-
    hyphened(V, Fields),
    length(Fields, N), memberchk(N, [1, 2, 3, 5, 6]),
    length(Ranges, N),
    append(Ranges, _, [1000-9999, 1-12, 1-31, 0-23, 0-59, 0-59]),
    maplist(in_range, Fields, Ranges),
    (   Fields = [T] -> true ; compound_name_arguments(T, date, Fields) ).

%   A thing named in a phrase ("on a day") is a referent, unbound when
%   it is read, which would match every chain: it is no time.
hyphened(V, [N]) :- nonvar(V), V = int(N).
hyphened(V, Fields) :-
    nonvar(V), V = expr(-, A, int(N)),
    hyphened(A, Before),
    append(Before, [N], Fields).

in_range(F, Low-High) :- between(Low, High, F).

%   A time that "on" names: a day, a minute or a second.
on_time(T) :- compound(T), compound_name_arity(T, date, A), A >= 3.

%   An "is" between a value and another value or an expression, not a
%   property: "is reusable" and "is greater than" are goals.
binding(Conds, predicate(_, be, _, V)) :-
    \+ ( member(P, Conds), property_of(P, V) ).

%   Bind an "is": the two values made one, or, for an expression, a goal
%   that computes it.
bind(predicate(_, be, R, V), Acc, Acc) :-
    value(V, X), \+ expression(X), !,
    value(R, Y),
    Y = X.
bind(predicate(_, be, R, expr(Op, A, B)), Acc, [R is E|Acc]) :-
    expression_value(expr(Op, A, B), E).

expression(X) :- compound(X), X \= '$VAR'(_), functor(X, F, 2), memberchk(F, [+, -, *, /]).

%   A goal of a condition, or none for one that only names a variable
%   (something, a thing) or is used by another condition (an owner's "of", an
%   adjective's property).
goal(_, object(_, something, dom, na, na, na), _) :- !, fail.
goal(_, object(_, thing, countable, na, eq, 1), _) :- !, fail.
goal(_, relation(_, of, _), _) :- !, fail.
goal(_, property(_, _, _), _) :- !, fail.
goal(_, property(_, _, _, _), _) :- !, fail.
goal(Conds, object(R, N, countable, na, eq, 1), G) :-
    !,
    (   member(relation(O, of, Owner), Conds), O == R
    ->  value(Owner, X), owned(N, X, R, G)
    ;   valued(Conds, R)
    ->  G = box(N, R)
    ;   G =.. [N, R]
    ).
goal(Conds, predicate(_, be, S, A), G) :-
    !,
    member(P, Conds), property_of(P, A),
    property_goal(P, S, G).
goal(_, predicate(_, Verb, S), G) :-
    !,
    value(S, X), G =.. [Verb, X].
goal(_, predicate(_, Verb, S, O), G) :-
    !,
    value(S, X), value(O, Y), G =.. [Verb, X, Y].
goal(_, formula(L, Op, R), G) :-
    comparison(Op, L, R, G).

%   A noun's referent that stands for a value, which makes the noun a box:
%   it "is" a number, a string, a sum or a variable, it is compared, or it
%   is what something is compared with. Any other is a thing, and the noun
%   its kind ("Nemo is a fish" is fish(nemo)).
valued(Conds, R) :-
    member(C, Conds),
    valued_by(C, Conds, R),
    !.

valued_by(predicate(_, be, R0, V), Conds, R) :- R0 == R, value_side(Conds, V).
valued_by(property(_, _, comp_than, R0), _, R) :- R0 == R.
valued_by(formula(L, _, Rt), _, R) :- ( L == R ; Rt == R ).

value_side(_, V) :- nonvar(V), memberchk(V, [int(_), real(_), string(_), expr(_, _, _)]), !.
value_side(Conds, V) :- member(object(V0, something, dom, na, na, na), Conds), V0 == V, !.
value_side(Conds, V) :- member(property(V0, _, comp_than, _), Conds), V0 == V, !.

property_of(property(A0, _, _), A) :- A0 == A.
property_of(property(A0, _, _, _), A) :- A0 == A.

%   "is Adjective" (pos), or "is greater/less than" a value.
property_goal(property(_, Adj, pos), S, G) :-
    value(S, X), G =.. [Adj, X].
property_goal(property(_, great, comp_than, C), S, X > Y) :- value(S, X), value(C, Y).
property_goal(property(_, large, comp_than, C), S, X > Y) :- value(S, X), value(C, Y).
property_goal(property(_, small, comp_than, C), S, X < Y) :- value(S, X), value(C, Y).
property_goal(property(_, little, comp_than, C), S, X < Y) :- value(S, X), value(C, Y).

%   Every condition is one the mapping knows: one it does not know is a
%   part of the text the notebook cannot state.
used_all(Others) :- forall(member(C, Others), known(C)).

known(object(_, something, dom, na, na, na)).
known(object(_, _, countable, na, eq, 1)).
known(relation(_, of, _)).
known(property(_, _, pos)).
known(property(_, _, comp_than, _)).
known(predicate(_, _, _)).
known(predicate(_, _, _, _)).
known(formula(_, Op, _)) :- comparison(Op, _, _, _).

%   A value: a referent (a variable, or bound by "is"), a number, a
%   string, an entity, or an expression of values.
value(V, V) :- var(V), !.
value(int(N), N) :- !.
value(string(S), T) :- !, atom_string(S, T).
value(named(Name), Entity) :- !, entity(Name, Entity).
value(expr(Op, A, B), E) :- !, expression_value(expr(Op, A, B), E).
value(V, V) :- atomic(V).

expression_value(expr(Op, A, B), E) :-
    memberchk(Op, [+, -, *, /]),
    value(A, X), value(B, Y),
    E =.. [Op, X, Y].

%   A proper name as the notebook's entity.
entity(Name, Entity) :-
    downcase_atom(Name, Lower),
    atomic_list_concat(Parts, '-', Lower),
    atomic_list_concat(Parts, '_', Entity).

comparison(Op, L, R, G) :-
    memberchk(Op-P, [(<)-(<), (>)-(>), (=<)-(=<), (>=)-(>=), (=)-(=:=)]),
    value(L, X), value(R, Y),
    G =.. [P, X, Y].

comparison_goal(G) :- compound(G), functor(G, F, 2), memberchk(F, [<, >, =<, >=, =:=, \==]).

%   A body's goals as a conjunction, each time it is read at named once.
%   Fails if two of its times are apart, as such a body could never hold
%   (docs/design.md § More of time).
body(Goals0, Body) :-
    each_time_once(Goals0, Goals),
    \+ ( member(during(T1), Goals), member(during(T2), Goals), times_apart(T1, T2) ),
    conjunction(Goals, Body).

each_time_once([], []).
each_time_once([G|Gs], [G|Rest]) :-
    (   G = during(_) -> exclude(==(G), Gs, Others) ; Others = Gs ),
    each_time_once(Others, Rest).

conjunction([G], G) :- !.
conjunction([G|Gs], (G, C)) :- conjunction(Gs, C).
