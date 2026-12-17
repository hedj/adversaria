:- encoding(utf8).
% Tests of prolog/ace_read.pl. Each test says what fault it catches. They
% need APE: run them in the Nix shell, which sets APE_HOME.
% Run: swipl -g run_tests -t halt prolog/tests/test_ace_read.pl

:- use_module('../ace').
:- use_module('../ace_read').
:- use_module('../now', [text_days/3]).
:- use_module(library(plunit)).

:- begin_tests(ace_read).

%   The statements a text reads as, with no user lexicon.
reads(Text, Statements) :-
    ace_lexicon([], _),
    ace_read(Text, read(_, Statements, _)).

test(an_owners_noun_and_its_value_are_a_fact) :-
    % Catches the owner and the value swapped, a possessive read
    % otherwise than "of", or a string kept as an atom.
    reads("The date of Buran-flight is 1988.", [fact(date(buran_flight, 1988))]),
    reads("Buran-flight's date is 1988.", [fact(date(buran_flight, 1988))]),
    reads("The label of Buran-flight is \"Buran's flight\".", [fact(label(buran_flight, L))]),
    assertion(string(L)).

test(a_noun_with_no_owner_is_a_box) :-
    % Catches "the income is 2000" read as a fact of one place, or not
    % at all: a box is box(Name, Value), as the boxes of the tutorial.
    reads("The income is 2000.", [fact(box(income, 2000))]).

test(a_noun_that_is_not_a_value_is_a_kind) :-
    % Catches a kind read as a box ("Nemo is a fish" as box(fish, ...)),
    % a name left as APE gives it (named('Nemo')), or a kind lost in a
    % rule or a constraint.
    reads("Nemo is a fish.", [fact(fish(nemo))]),
    reads("Every fish is an animal.", [rule(animal(X), fish(X))]),
    reads("Every fish swims.", [rule(swim(Y), fish(Y))]),
    reads("No fish is a bird.", [constraint((fish(Z), bird(Z)))]),
    assertion(X-Y-Z == '$VAR'(0)-'$VAR'(0)-'$VAR'(0)).

test(a_rule_concludes_one_thing_of_what_it_names) :-
    % Catches "Every fish has a fin" read as "anything a fish has is a
    % fin" (a conclusion of more than one goal), or a rest of Y that the
    % condition does not name (a head variable the body does not bind).
    ace_lexicon([], _),
    ace_read("Every fish has a fin.", unread(_, unstated, _)),
    ace_read("If the income is X then the rest is Y.", unread(_, unstated, _)).

test(something_with_no_name_is_not_a_fact) :-
    % Catches "A fish is an animal", which ACE reads as one fish with no
    % name, stated as a fact with a variable in it, or not told apart
    % from a text with a part the notebook cannot state.
    ace_lexicon([], _),
    ace_read("A fish is an animal.", unread(_, unnamed, _)).

test(an_adjective_and_a_verb_are_facts_of_their_entities) :-
    % Catches a proper name kept with its capitals or hyphens, or a verb's
    % subject and object swapped.
    reads("Buran is a:reusable.", [fact(reusable(buran))]),
    reads("Buran-flight follows Energia-launch.", [fact(follow(buran_flight, energia_launch))]).

test(a_source_that_says_something_makes_claims_not_facts) :-
    % Catches what a source says taken as the user's own belief.
    reads("Talk-notes says that the date of Buran-flight is 1989.",
          [claim("Talk-notes", date(buran_flight, 1989))]).

test(if_then_a_value_is_a_rule) :-
    % Catches the head's value left unbound, or the sum not computed.
    reads("If the income is X and the rent is Y then the rest is X - Y.",
          [rule(rest(R), (box(income, A), box(rent, B), R is A - B))]),
    assertion(R-A-B == '$VAR'(0)-'$VAR'(1)-'$VAR'(2)).

test(what_must_not_be_is_a_constraint) :-
    % Catches a comparison that must hold read as one that must not, a
    % negation lost, or "more than 1" not read as two different values.
    reads("If the rent is X and the food is Y and the income is Z then X + Y =< Z.",
          [constraint((box(rent, A), box(food, B), box(income, C), \+ A + B =< C))]),
    assertion(A-B-C == '$VAR'(0)-'$VAR'(1)-'$VAR'(2)),
    reads("It is false that the rent is greater than the income.",
          [constraint((box(rent, R), box(income, I), R > I))]),
    assertion(R-I == '$VAR'(0)-'$VAR'(1)),
    reads("Nothing has more than 1 date.",
          [constraint((date(E, D1), date(E, D2), D1 \== D2))]),
    assertion(E-D1-D2 == '$VAR'(0)-'$VAR'(1)-'$VAR'(2)).

test(a_negation_of_what_a_noun_names_is_read_as_it_is_false_that) :-
    % Catches "not" of a noun's thing left unread, the nouns it uses left
    % outside it or only those next to it moved in, its time lost, or
    % its nouns moved in where a verb outside uses them too: "The owner
    % of Well-3 swims" then reads as Nemo swimming.
    reads("The lead of Well-3 is not 18.", [constraint(lead(well_3, 18))]),
    reads("The lead of Well-3 was not 18 in 2024.",
          [constraint((lead(well_3, 18), during(2024)))]),
    reads("The repair is not greater than 1200.", [constraint((box(repair, R), R > 1200))]),
    reads("The lead of the well of Farm-2 is not 18.",
          [constraint((lead(W, 18), well(farm_2, W)))]),
    reads("The owner of Well-3 does not swim.", [constraint((owner(well_3, O), swim(O)))]),
    reads("The lead of Well-3 is not 18. Nemo swims.",
          [constraint(lead(well_3, 18)), fact(swim(nemo))]),
    assertion(R-W-O == '$VAR'(0)-'$VAR'(0)-'$VAR'(0)),
    ace_lexicon([], _),
    ace_read("The owner of Well-3 swims and the owner of Well-3 is not Nemo.", Shared),
    assertion(Shared = unread(_, _, _)).

test(a_comparison_follows_the_goals_that_give_its_values) :-
    % Catches a comparison put before the goal that gives one of its
    % values, as APE names "the lead of Well-4" after "greater than": the
    % reasoner then compares a value not yet given, an error.
    reads("It is false that the lead of Well-3 is greater than the lead of Well-4.",
          [constraint((lead(well_3, A), lead(well_4, B), A > B))]),
    assertion(A-B == '$VAR'(0)-'$VAR'(1)),
    reads("Is the lead of Well-3 greater than the lead of Well-4?",
          [question(none, (lead(well_3, C), lead(well_4, D), C > D))]),
    assertion(C-D == '$VAR'(0)-'$VAR'(1)).

test(a_box_holds_one_value) :-
    % Catches "value" read as a relation value(E, V), which no box is:
    % a box's value is the second place of box(Name, Value), so "Nothing
    % has more than 1 value" is the constraint that a box holds one.
    reads("Nothing has more than 1 value.",
          [constraint((box(B, V1), box(B, V2), V1 \== V2))]),
    assertion(B-V1-V2 == '$VAR'(0)-'$VAR'(1)-'$VAR'(2)).

test(a_time_phrase_gives_the_facts_of_its_verb_a_time) :-
    % Catches a month, a year or a day not read as a time, the time put
    % on the wrong fact, or on a fact of another sentence.
    reads("The lead of Well-3 is 18 in March.",
          [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), march))]),
    reads("The lead of Well-3 is 18 in 2024.",
          [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), 2024))]),
    reads("The lead of Well-3 is 18 on 2024-03-15.",
          [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), date(2024, 3, 15)))]),
    reads("Nemo swims in June.", [fact(swim(nemo)), fact(holds_at(swim(nemo), june))]),
    reads("The lead of Well-3 is 18 in March. The label of Well-3 is \"Well 3\".",
          [fact(lead(well_3, 18)), fact(label(well_3, _)), fact(holds_at(lead(well_3, 18), march))]).

test(a_source_claims_the_time_with_the_fact) :-
    % Catches the time of what a source says taken as the user's own.
    reads("Council says that the lead of Well-3 is 9 in 2023.",
          [claim("Council", lead(well_3, 9)), claim("Council", holds_at(lead(well_3, 9), 2023))]).

test(a_claim_holds_at_the_time_it_was_said) :-
    % Catches a time between a verb of saying and "that" left not ACE; the
    % claim not given that time, or given it over a time of its own; a
    % past in the claim not held before the saying; the saying not kept
    % as the user's fact; a past form of saying, or a past before it in
    % the text, left unread; the time of "reports", after which APE stops
    % at "that", not "2023", left unread, or read only where APE then
    % reads to the end, as the tokens after the phrase are numbered lower
    % once it is taken out; and the second saying of a
    % sentence given the first one's time (docs/design.md § More of time).
    Nine = lead(well_3, 9), Eighteen = lead(well_3, 18),
    reads("Council says in 2023 that the lead of Well-3 is 9.",
          [claim("Council", Nine), claim("Council", holds_at(Nine, 2023)),
           fact(said_at("Council", Nine, 2023))]),
    reads("Council says in 2023 that the lead of Well-3 is 9 in 2020.",
          [claim("Council", Nine), fact(said_at("Council", Nine, 2023)),
           claim("Council", holds_at(Nine, 2020))]),
    reads("The lead of Well-4 was 3. Council said in 2023 that the lead of Well-3 was 18.",
          [fact(lead(well_4, 3)), fact(holds_at(lead(well_4, 3), past)),
           claim("Council", Eighteen), fact(said_at("Council", Eighteen, 2023)),
           claim("Council", holds_at(Eighteen, span(open, 2023)))]),
    reads("Lab-2 reports on 2023-03-15 that Nemo swam.",
          [claim("Lab-2", swim(nemo)), fact(said_at("Lab-2", swim(nemo), date(2023, 3, 15))),
           claim("Lab-2", holds_at(swim(nemo), span(open, date(2023, 3, 15))))]),
    reads("Council says in 2023 that Nemo swims and Lab-2 says in 2024 that Dory swims.",
          [claim("Council", swim(nemo)), claim("Council", holds_at(swim(nemo), 2023)),
           fact(said_at("Council", swim(nemo), 2023)),
           claim("Lab-2", swim(dory)), claim("Lab-2", holds_at(swim(dory), 2024)),
           fact(said_at("Lab-2", swim(dory), 2024))]).

test(a_past_in_a_claim_holds_before_the_saying_starts) :-
    % Catches a past held before a saying's end, or at a span; or one
    % held before a saying with no start not held before its end, which
    % is all the text tells.
    Lead = lead(well_3, 18),
    forall(member(Text-Said-Before,
                  ["Council says from 2023 until 2024 that the lead of Well-3 was 18."
                       -span(2023, 2024)-span(open, 2023),
                   "Council says after 2023 that the lead of Well-3 was 18."
                       -span(2024, open)-span(open, 2024),
                   "Council says until 2024 that the lead of Well-3 was 18."
                       -span(open, 2024)-span(open, 2024)]),
           reads(Text, [claim("Council", Lead), fact(said_at("Council", Lead, Said)),
                        claim("Council", holds_at(Lead, Before))])).

test(a_time_of_saying_that_is_no_one_time_is_not_read) :-
    % Catches a place, or two times, taken out as the time of the saying
    % and read as one; the past before a month of no year read; or a
    % phrase that says more than a time taken out, and what more it says
    % dropped: the text says more than its statements would.
    ace_lexicon([], _),
    forall(member(T, ["Council says in Room-1 that the lead of Well-3 is 9.",
                      "Council says in 2023 in 2024 that the lead of Well-3 is 9.",
                      "Council says in March that the lead of Well-3 was 18."]),
           ( ace_read(T, R), assertion(R = unread(_, _, _)) )),
    ace_read("Council says in 2023 and Lab-2 swims that Nemo swims.", More),
    assertion(More \= read(_, _, _)).

test(phrases_that_start_and_stop_a_time_give_a_span) :-
    % Catches a start or a stop not read, read at the wrong end, "after"
    % not moved to the end of its time (the last day of a year too), the
    % two phrases of one verb kept as two times, or a past verb given past
    % as well as its span.
    Lead = lead(well_3, 18),
    forall(member(Text-Span,
                  ["The lead of Well-3 is 18 from 2024 until 2025."-span(2024, 2025),
                   "The lead of Well-3 is 18 from 2024."-span(2024, open),
                   "The lead of Well-3 is 18 until 2025."-span(open, 2025),
                   "The lead of Well-3 is 18 before 2025."-span(open, 2025),
                   "The lead of Well-3 is 18 after 2024."-span(2025, open),
                   "The lead of Well-3 is 18 after 2024-03-15."-span(date(2024, 3, 16), open),
                   "The lead of Well-3 is 18 after 2024-12-31."-span(date(2025, 1, 1), open),
                   "The lead of Well-3 was 18 until 2025."-span(open, 2025)]),
           reads(Text, [fact(Lead), fact(holds_at(Lead, Span))])),
    reads("Council says that the lead of Well-3 is 9 until 2025.",
          [claim("Council", lead(well_3, 9)),
           claim("Council", holds_at(lead(well_3, 9), span(open, 2025)))]).

test(a_clock_time_on_its_day_is_its_minute_or_second) :-
    % Catches a clock time not read as its minute on the day written with
    % it, before it or after it; AM or PM read on the wrong half of the
    % day (12AM and 12PM above all); the seconds dropped, or a second
    % read where none is written; a clock time in a span not giving its
    % end; "after" not moved to the next minute, across a year; or a
    % negation at a minute not holding at that minute (docs/design.md
    % § Granules of time).
    Lead = lead(well_3, 18),
    forall(member(Text-Time,
                  ["The lead of Well-3 is 18 at 12PM on 2026-12-15."-date(2026, 12, 15, 12, 0),
                   "The lead of Well-3 is 18 on 2026-12-15 at 12PM."-date(2026, 12, 15, 12, 0),
                   "The lead of Well-3 is 18 at 12 PM on 2026-12-15."-date(2026, 12, 15, 12, 0),
                   "The lead of Well-3 is 18 at 12:30 PM on 2026-12-15."-date(2026, 12, 15, 12, 30),
                   "The lead of Well-3 is 18 at 12AM on 2026-12-15."-date(2026, 12, 15, 0, 0),
                   "The lead of Well-3 is 18 at 1pm on 2026-12-15."-date(2026, 12, 15, 13, 0),
                   "The lead of Well-3 is 18 at 9:05am on 2026-12-15."-date(2026, 12, 15, 9, 5),
                   "The lead of Well-3 is 18 at 14:30 on 2026-12-15."-date(2026, 12, 15, 14, 30),
                   "The lead of Well-3 is 18 at 00:00 on 2026-12-15."-date(2026, 12, 15, 0, 0),
                   "The lead of Well-3 is 18 at 14:30:15 on 2026-12-15."-date(2026, 12, 15, 14, 30, 15),
                   "The lead of Well-3 was 18 at 12PM on 2026-12-15."-date(2026, 12, 15, 12, 0),
                   "The lead of Well-3 is 18 from 9AM on 2026-12-15 until 5PM on 2026-12-15."
                       -span(date(2026, 12, 15, 9, 0), date(2026, 12, 15, 17, 0)),
                   "The lead of Well-3 is 18 after 11:59PM on 2026-12-31."
                       -span(date(2027, 1, 1, 0, 0), open),
                   "The lead of Well-3 is 18 until 2026-12-15 at 14:30:15."
                       -span(open, date(2026, 12, 15, 14, 30, 15))]),
           reads(Text, [fact(Lead), fact(holds_at(Lead, Time))])),
    reads("The lead of Well-3 was not 18 at 12PM on 2026-12-15.",
          [constraint((Lead, during(date(2026, 12, 15, 12, 0))))]),
    reads("The label of Well-3 is \"at 12PM on 2026-12-15\".",
          [fact(label(well_3, "at 12PM on 2026-12-15"))]).

test(a_clock_time_out_of_range_is_not_read) :-
    % Catches an hour, a minute or a second out of its range read as a
    % time, written as a clock time or as ISO 8601 writes it; an hour with
    % no minutes and no AM or PM read as a clock time; or a clock time
    % joined to a day that is already a minute.
    forall(member(Text, ["The lead of Well-3 is 18 at 13PM on 2026-12-15.",
                         "The lead of Well-3 is 18 at 0AM on 2026-12-15.",
                         "The lead of Well-3 is 18 at 24:00 on 2026-12-15.",
                         "The lead of Well-3 is 18 at 12:60 on 2026-12-15.",
                         "The lead of Well-3 is 18 at 12:30:60 on 2026-12-15.",
                         "The lead of Well-3 is 18 at 12:5 on 2026-12-15.",
                         "The lead of Well-3 is 18 at 12 on 2026-12-15.",
                         "The lead of Well-3 is 18 at 12PM on 2026-12-15-12-0.",
                         "The lead of Well-3 is 18 on 2026-12-15-24-0.",
                         "The lead of Well-3 is 18 on 2026-12-15-12-60."]),
           ( ace_lexicon([], _), ace_read(Text, R), assertion(R \= read(_, _, _)) )).

test(a_month_of_a_year_is_read_after_in) :-
    % Catches a month of a year (ISO 8601) not read after "in", read
    % after "on", which names a day or finer, a day read after "in", a
    % month out of range read, or "after" a month not moved to the next
    % month, across a year.
    Lead = lead(well_3, 18),
    reads("The lead of Well-3 is 18 in 2026-12.", [fact(Lead), fact(holds_at(Lead, date(2026, 12)))]),
    reads("The lead of Well-3 is 18 after 2026-12.",
          [fact(Lead), fact(holds_at(Lead, span(date(2027, 1), open)))]),
    forall(member(Text, ["The lead of Well-3 is 18 on 2026-12.",
                         "The lead of Well-3 is 18 in 2026-12-15.",
                         "The lead of Well-3 is 18 in 2026-13."]),
           ( ace_lexicon([], _), ace_read(Text, R), assertion(R \= read(_, _, _)) )).

test(a_span_that_cannot_be_ordered_or_holds_no_day_is_not_read) :-
    % Catches a span read with a month of no year, which has no order;
    % one that stops before it starts; or "to", which may or may not
    % include its year, read as one or the other.
    forall(member(Text, ["The lead of Well-3 is 18 from March.",
                         "The lead of Well-3 is 18 from 2025 until 2024.",
                         "The lead of Well-3 is 18 from 2024 until 2024.",
                         "The lead of Well-3 is 18 from 2024 to 2025."]),
           ( ace_lexicon([], _), ace_read(Text, R), assertion(R = unread(_, _, _)) )).

test(a_past_verb_is_read_as_the_present_at_a_past_time) :-
    % Catches the past not read, read with no time (as the present), its
    % time put on a fact of another sentence, or an intransitive verb
    % (with no participle in the lexicon) or a regular one left unread.
    reads("The lead of Well-3 was 18.",
          [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), past))]),
    reads("Nemo swam.", [fact(swim(nemo)), fact(holds_at(swim(nemo), past))]),
    reads("Lab-1 tested Well-3.",
          [fact(test(lab_1, well_3)), fact(holds_at(test(lab_1, well_3), past))]),
    reads("Nemo swims. Dory swam.",
          [fact(swim(nemo)), fact(swim(dory)), fact(holds_at(swim(dory), past))]),
    reads("Nemo arrived.", [fact(arrive(nemo)), fact(holds_at(arrive(nemo), past))]).

test(a_past_verb_with_a_time_of_its_own_takes_that_time) :-
    % Catches past put beside a time the text names, or a claim in the
    % past read as the user's own.
    reads("The lead of Well-3 was 18 in March.",
          [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), march))]),
    reads("Council said that the lead of Well-3 was 9.",
          [claim("Council", lead(well_3, 9)), claim("Council", holds_at(lead(well_3, 9), past))]).

test(only_the_verb_respelled_is_read_in_the_past) :-
    % Catches the past put on every verb of the respelled verb's lemma in
    % its sentence: a present "is" or "swims" beside a past one read as
    % past, or a past rule with a time of its own left unread, as its
    % present conclusion was read as past.
    reads("The lead of Well-3 was 18 and the lead of Well-4 is 12.",
          [fact(lead(well_3, 18)), fact(lead(well_4, 12)),
           fact(holds_at(lead(well_3, 18), past))]),
    reads("Nemo swam in 2024 and Dory swims.",
          [fact(swim(nemo)), fact(swim(dory)), fact(holds_at(swim(nemo), 2024))]),
    reads("Nemo did not swim in 2024 and Dory swims.",
          [constraint((swim(nemo), during(2024))), fact(swim(dory))]),
    reads("If the lead of a well was greater than 15 in 2024 then the well is unsafe.",
          [rule(unsafe(W), (well(W), lead(W, L), L > 15, during(2024)))]),
    assertion(W-L == '$VAR'(0)-'$VAR'(1)).

test(a_past_the_reader_cannot_state_is_not_read) :-
    % Catches a past read as the present where no time can be stated: a
    % negation, a rule, a passive, and the future.
    ace_lexicon([], _),
    forall(member(T, ["Nemo will swim.", "Did Nemo swim?"]),
           ( ace_read(T, R), assertion(R = not_ace(_)) )),
    ace_read("Nemo did not swim.", Negated),
    assertion(Negated = unread(_, _, _)),
    ace_read("If Nemo swam then Dory swims.", Rule),
    assertion(Rule = unread(_, _, _)),
    % A passive in the past: the "was" respelled is found as no verb.
    ace_read("Well-3 was tested by Lab-1.", P),
    assertion(P \= read(_, _, _)).

test(a_past_that_names_no_date_is_undated) :-
    % Catches a past with no date, where the notebook reads no time, said
    % to be unstated, which does not tell the writer to add the date; or a
    % text that a date would not make read said to be undated.
    ace_lexicon([], _),
    forall(member(T, ["The lead of Well-3 was not 18.", "Lab-1 did not test Well-3.",
                      "If Nemo swam then Dory swims."]),
           ( ace_read(T, R), assertion(R = unread(_, undated, _)) )),
    forall(member(T2, ["Council said that Nemo did not swim.", "Every fish has a fin."]),
           ( ace_read(T2, R2), assertion(R2 = unread(_, unstated, _)) )).

test(did_not_is_the_past_of_does_not) :-
    % Catches "did not" left not ACE, the verb of another "did not" in
    % the sentence marked past in its place, or "did" with no "not"
    % respelled.
    reads("Nemo did not swim in 2024.", [constraint((swim(nemo), during(2024)))]),
    reads("The owner of Well-3 did not test Well-4 in 2024.",
          [constraint((owner(well_3, O), test(O, well_4), during(2024)))]),
    assertion(O == '$VAR'(0)),
    reads("Nemo did not swim in 2024 and Dory did not sink in 2025.",
          [constraint((swim(nemo), during(2024))), constraint((sink(dory), during(2025)))]),
    ace_lexicon([], _),
    ace_read("Nemo did not swim and Dory did not sink in 2024.", Half),
    assertion(Half = unread(_, _, _)),
    ace_read("Nemo did swim in 2024.", Did),
    assertion(Did = not_ace(_)).

%   Read on 4 December 2026.
reads_on_the_day(Text, Statements) :-
    ace_lexicon([], _),
    ace_read(Text, words([], []), date(2026, 12, 4), read(_, Statements, _)).

%   The statements a text reads as on Day, with no user lexicon.
reads_on(Day, Text, Statements) :-
    ace_lexicon([], _),
    ace_read(Text, words([], []), Day, read(_, Statements, _)).

test(a_weekday_is_the_latest_on_or_before_the_day) :-
    % Catches a weekday not read on the day, read as the next one, as the
    % one a week before when the day is that weekday, or across a month
    % or a year wrongly; read where it is a name, in a string, or with
    % no day; or not given to a clock time or a span (docs/design.md
    % § Granules of time). 17 December 2026 is a Thursday.
    Thu = date(2026, 12, 17),
    Lead = lead(well_3, 18),
    forall(member(Day-Text-Time,
                  [Thu-"The lead of Well-3 was 18 on Tuesday."-date(2026, 12, 15),
                   Thu-"The lead of Well-3 was 18 on Thursday."-date(2026, 12, 17),
                   Thu-"The lead of Well-3 was 18 on Friday."-date(2026, 12, 11),
                   date(2026, 12, 1)-"The lead of Well-3 was 18 on Sunday."-date(2026, 11, 29),
                   date(2026, 1, 1)-"The lead of Well-3 was 18 on Monday."-date(2025, 12, 29),
                   Thu-"The lead of Well-3 was 18 at 12PM on Tuesday."-date(2026, 12, 15, 12, 0),
                   Thu-"The lead of Well-3 was 18 from Monday until Wednesday."
                       -span(date(2026, 12, 14), date(2026, 12, 16))]),
           reads_on(Day, Text, [fact(Lead), fact(holds_at(Lead, Time))])),
    reads_on(Thu, "The lead of Well-3 was not 18 on Tuesday.",
             [constraint((Lead, during(date(2026, 12, 15))))]),
    reads_on(Thu, "Tuesday swims.", [fact(swim(tuesday))]),
    reads_on(Thu, "The label of Well-3 is \"on Tuesday\".", [fact(label(well_3, "on Tuesday"))]),
    ace_read("The lead of Well-3 was 18 on Tuesday.", NoDay),
    assertion(NoDay = unread(_, _, _)).

test(a_month_is_the_latest_that_starts_on_or_before_the_day) :-
    % Catches a month read as the next one, as last year's when it is
    % this month, or as this year's when it is still to come; read where
    % it is a name or in lower case; not read in a span; or read as a
    % month of a year with no day, where it is still any year's month.
    Lead = lead(well_3, 18),
    forall(member(Day-Text-Time,
                  [date(2026, 12, 17)-"The lead of Well-3 was 18 in December."-date(2026, 12),
                   date(2026, 12, 1)-"The lead of Well-3 was 18 in December."-date(2026, 12),
                   date(2026, 3, 3)-"The lead of Well-3 was 18 in December."-date(2025, 12),
                   date(2026, 12, 17)-"The lead of Well-3 was 18 in March."-date(2026, 3),
                   date(2026, 12, 17)-"The lead of Well-3 was 18 until December."
                       -span(open, date(2026, 12))]),
           reads_on(Day, Text, [fact(Lead), fact(holds_at(Lead, Time))])),
    reads_on(date(2026, 12, 17), "The lead of March is 18.", [fact(lead(march, 18))]),
    forall(member(Text, ["The lead of Well-3 was 18 in march.", "The lead of Well-3 was 18 on tuesday."]),
           ( ace_lexicon([], _), ace_read(Text, words([], []), date(2026, 12, 17), R),
             assertion(R \= read(_, _, _)) )),
    reads("The lead of Well-3 is 18 in March.", [fact(Lead), fact(holds_at(Lead, march))]).

test(a_clock_time_with_no_day_is_of_the_day_it_is_read_on) :-
    % Catches a clock time with no day not read on the day, or a span of
    % two clock times and one day given that day for one end only, or the
    % day it is read on in place of the day written; and a clock time
    % with no day read when there is no day to read it on.
    D = date(2026, 12, 17),
    Lead = lead(well_3, 18),
    Work = span(date(2026, 12, 15, 9, 0), date(2026, 12, 15, 17, 0)),
    forall(member(Text-Time,
                  ["The lead of Well-3 was 18 at 12PM."-date(2026, 12, 17, 12, 0),
                   "The lead of Well-3 was 18 at 12PM today."-date(2026, 12, 17, 12, 0),
                   "The lead of Well-3 was 18 until 14:30:15."-span(open, date(2026, 12, 17, 14, 30, 15)),
                   "The lead of Well-3 was 18 from 9AM until 5PM."
                       -span(date(2026, 12, 17, 9, 0), date(2026, 12, 17, 17, 0)),
                   "The lead of Well-3 was 18 from 9AM until 5PM on 2026-12-15."-Work,
                   "The lead of Well-3 was 18 on 2026-12-15 from 9AM until 5PM."-Work,
                   "The lead of Well-3 was 18 from 9AM before 5PM on 2026-12-15."-Work]),
           reads_on(D, Text, [fact(Lead), fact(holds_at(Lead, Time))])),
    reads_on(D, "The lead of Well-3 was not 18 at 12PM.",
             [constraint((Lead, during(date(2026, 12, 17, 12, 0))))]),
    ace_read("The lead of Well-3 was 18 at 12PM.", NoDay),
    assertion(NoDay = not_ace(_)).

test(a_text_that_is_not_ace_is_told_in_its_own_words) :-
    % Catches APE's message echoing the text as respelled for it: "in
    % 2026 - 3 2024" for "in March 2024", or the day for "now", which the
    % user never wrote; or a text that reads made not ACE by it.
    forall(member(Text-Words,
                  ["The lab found 18 parts per billion in Well 3 in March 2024."-"in March 2024",
                   "The lab found 18 parts per billion now."-"now",
                   "The lab found 18 parts per billion at 12PM on Tuesday."-"at 12 PM on Tuesday"]),
           ( ace_lexicon([], _),
             ace_read(Text, words([], []), date(2026, 12, 17), not_ace(Ms)),
             memberchk(message(error, sentence, _, _, Echo, _), Ms),
             assertion(sub_string(Echo, _, _, _, Words)) )),
    reads_on(date(2026, 12, 17), "The lead of Well-3 was 18 on Tuesday.",
             [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), date(2026, 12, 15)))]).

%   Text read with Early for its characters before the first occurrence
%   of Part, and Late from there on.
reads_written(Text, Part, Early, Late, Statements) :-
    sub_string(Text, Before, _, _, Part), !,
    ace_lexicon([], _),
    ace_read(Text, words([], []), days([0-Early, Before-Late]), read(_, Statements, _)).

test(each_time_word_takes_the_day_its_own_words_were_written) :-
    % Catches a time word read on the day of the rest of its text, of the
    % text after it, or of its first character, not of its own words; a
    % clock time read on the earliest day of its words, not the latest; a
    % fact in the past held before a day other than the latest of its
    % text; a seal's date not read as its local day; or runs of days
    % that do not fit their text read (docs/design.md § Granules of
    % time). 10 December 2026 is a Thursday, as is the 17th.
    Lead = lead(well_3, 18),
    Dec10 = date(2026, 12, 10), Dec17 = date(2026, 12, 17),
    reads_written("The lead of Well-3 was 18 on Tuesday.", "Tuesday", Dec10, Dec17,
                  [fact(Lead), fact(holds_at(Lead, date(2026, 12, 15)))]),
    reads_written("The lead of Well-3 was 18 on Tuesday.", "Tuesday", Dec17, Dec10,
                  [fact(Lead), fact(holds_at(Lead, date(2026, 12, 8)))]),
    reads_written("The lead of Well-3 was 18 on Tuesday.", ".", Dec10, Dec17,
                  [fact(Lead), fact(holds_at(Lead, date(2026, 12, 8)))]),
    reads_written("The lead of Well-3 was 18 at 12PM.", "at 12PM", Dec17, Dec10,
                  [fact(Lead), fact(holds_at(Lead, date(2026, 12, 10, 12, 0)))]),
    reads_written("The lead of Well-3 was 18 at 12PM.", "PM", Dec10, Dec17,
                  [fact(Lead), fact(holds_at(Lead, date(2026, 12, 17, 12, 0)))]),
    reads_written("The lead of Well-3 is 18 now.", "now", Dec17, Dec10,
                  [fact(Lead), fact(holds_at(Lead, Dec10))]),
    reads_written("The lead of Well-3 was 18.", "18", Dec10, Dec17,
                  [fact(Lead), fact(holds_at(Lead, span(open, Dec17)))]),
    reads_written("The lead of Well-3 was 18.", "18", Dec17, Dec10,
                  [fact(Lead), fact(holds_at(Lead, span(open, Dec17)))]),
    Seal = "2026-12-10T12:00:00Z",
    parse_time(Seal, iso_8601, Stamp),
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), local),
    reads_written("The lead of Well-3 is 18 now.", "now", today, sealed(Seal),
                  [fact(Lead), fact(holds_at(Lead, date(Y, M, D)))]),
    catch(ace_read("Nemo swims.", words([], []), days([0-Dec10, 40-Dec17]), _), E, true),
    assertion(subsumes_term(error(type_error(nonneg, _), _), E)),
    forall(member(Runs, [[1-Dec10], []]),
           (   catch(ace_read("Nemo swims.", words([], []), days(Runs), _), E2, true),
               assertion(subsumes_term(error(domain_error(runs_from_0, Runs), _), E2))
           )),
    text_days(days([]), "", Days),
    assertion(Days == []).

test(now_and_today_are_the_day_they_were_written) :-
    % Catches "now" or "today" not read as the day, read as a span where
    % no "from", "until", "before" or "after" names one, or read inside
    % a string, in a name or with no day; a fact in the past not held
    % before the day, or one with a time of its own given that span; a
    % question's or a constraint's "now" not the time it asks or holds
    % at; and today not the computer's date (docs/design.md § More of
    % time, Now).
    D = date(2026, 12, 4),
    reads_on_the_day("The lead of Well-3 is 12 now.",
                     [fact(lead(well_3, 12)), fact(holds_at(lead(well_3, 12), D))]),
    reads_on_the_day("The lead of Well-3 is 12 today.",
                     [fact(lead(well_3, 12)), fact(holds_at(lead(well_3, 12), D))]),
    reads_on_the_day("The lead of Well-3 is 12 from now.",
                     [fact(lead(well_3, 12)), fact(holds_at(lead(well_3, 12), span(D, open)))]),
    reads_on_the_day("The lead of Well-3 was 18 until today.",
                     [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), span(open, D)))]),
    reads_on_the_day("The lead of Well-3 was 18 before now.",
                     [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), span(open, D)))]),
    reads_on_the_day("The lead of Well-3 is 12 after now.",
                     [fact(lead(well_3, 12)),
                      fact(holds_at(lead(well_3, 12), span(date(2026, 12, 5), open)))]),
    reads_on_the_day("The lead of Well-3 was 18.",
                     [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), span(open, D)))]),
    reads_on_the_day("The lead of Well-3 was 18 in 2024.",
                     [fact(lead(well_3, 18)), fact(holds_at(lead(well_3, 18), 2024))]),
    reads_on_the_day("Council said that the lead of Well-3 was 9.",
                     [claim("Council", lead(well_3, 9)),
                      claim("Council", holds_at(lead(well_3, 9), span(open, D)))]),
    reads_on_the_day("What is the lead of Well-3 now?",
                     [question(X, (lead(well_3, X), during(D)))]),
    reads_on_the_day("It is false that the lead of Well-3 is 18 now.",
                     [constraint((lead(well_3, 18), during(D)))]),
    reads_on_the_day("The label of Well-3 is \"now\".", [fact(label(well_3, "now"))]),
    reads_on_the_day("The lead of Now-1 is 12.", [fact(lead(now_1, 12))]),
    ace_read("The lead of Well-3 is 12 now.", NoDay),
    assertion(NoDay = not_ace(_)),
    ace_read("The lead of Well-3 is 12 now.", words([], []), today, read(_, Today, _)),
    get_time(Stamp),
    stamp_date_time(Stamp, date(Y, M, Dd, _, _, _, _, _, _), local),
    assertion(Today == [fact(lead(well_3, 12)), fact(holds_at(lead(well_3, 12), date(Y, M, Dd)))]).

test(a_question_asks_of_a_time) :-
    % Catches a question's time phrase not read or put on no goal, a time
    % it names asked as a time stated rather than the time it asks at
    % (docs/design.md § More of time), "when" not answered by the time,
    % "the latest" not read, and a question in the past asked of no time
    % or of the time past alone.
    reads("What is the lead of Well-3 in 2024?",
          [question(X, (lead(well_3, X), during(2024)))]),
    reads("What is the lead of Well-3 until 2025?",
          [question(Y, (lead(well_3, Y), during(span(open, 2025))))]),
    reads("When is the lead of Well-3 18?",
          [question(T, (lead(well_3, 18), holds_at(lead(well_3, 18), T)))]),
    reads("What is the latest lead of Well-3?",
          [question(L, (lead(well_3, L), latest(lead(well_3, L))))]),
    reads("Is the lead of Well-3 18 in 2024?",
          [question(none, (lead(well_3, 18), during(2024)))]),
    reads("What was the lead of Well-3?",
          [question(P, (lead(well_3, P), holds_at(lead(well_3, P), Any)))]),
    assertion(P \== Any),
    assertion(Any = '$VAR'(_)).

test(a_time_phrase_in_a_rule_or_a_constraint_is_the_time_it_holds_at) :-
    % Catches a time phrase in a condition, a conclusion or a negation not
    % read, read as a time stated (holds_at), or named twice; a past in a
    % rule read; and a body whose times are apart read, though it could
    % never hold (docs/design.md § More of time).
    reads("If the lead of a well is greater than 15 in 2024 then the well is unsafe.",
          [rule(unsafe(W), (well(W), lead(W, L), L > 15, during(2024)))]),
    reads("If the lead of a well is greater than 15 then the well is unsafe in 2024.",
          [rule(unsafe(W2), (well(W2), lead(W2, L2), L2 > 15, during(2024)))]),
    reads("If the lead of a well is greater than 15 in 2024 then the well is unsafe in 2024.",
          [rule(unsafe(W3), (well(W3), lead(W3, L3), L3 > 15, during(2024)))]),
    reads("If the repair is X in 2024 then X + 400 =< 2000.",
          [constraint((box(repair, X), during(2024), \+ X + 400 =< 2000))]),
    reads("It is false that the lead of Well-3 is 18 in 2024.",
          [constraint((lead(well_3, 18), during(2024)))]),
    reads("If the lead of a well is greater than 15 from 2024 then the well is unsafe.",
          [rule(unsafe(W4), (well(W4), lead(W4, L4), L4 > 15, during(span(2024, open))))]),
    assertion(W-L == '$VAR'(0)-'$VAR'(1)),
    forall(member(Text, ["If the lead of a well was greater than 15 then the well is unsafe.",
                         "If the repair is X in 2024 and the survey is Y in 2025 then the cost is X + Y."]),
           ( ace_lexicon([], _), ace_read(Text, R), assertion(R = unread(_, _, _)) )).

test(the_latest_is_asked_not_stated) :-
    % Catches "the latest" read as a fact, latest(...) stored as if it
    % were one.
    ace_lexicon([], _),
    ace_read("The latest lead of Well-3 is 12.", R),
    assertion(R = unread(_, _, _)).

test(each_irregular_past_is_of_a_verb_of_the_lexicon) :-
    % Catches a misspelt lemma in the list of irregular pasts, which would
    % never be found, and the singular not tried first.
    findall(P-L, ( past:irregular(P, L), \+ past:verb(L) ), Missing),
    assertion(Missing == []),
    past:present_forms(swam, swim, Forms),
    assertion(Forms == [swims, swim]).

test(a_phrase_that_is_no_time_is_not_read) :-
    % Catches a place, or a number too short to be a year, read as a
    % time: the text says more than its facts would.
    ace_lexicon([], _),
    ace_read("The lead of Well-3 is 18 in Kestrel-Vale.", R1),
    assertion(R1 = unread(_, unstated, _)),
    ace_read("The lead of Well-3 is 18 in 12.", R2),
    assertion(R2 = unread(_, unstated, _)).

test(a_thing_named_in_a_time_phrase_is_no_time) :-
    % Catches the referent of a thing in a time phrase, unbound when it
    % is read, taken for a time: "in a year" raised an error, and "on a
    % day" read as 1000-01-01, the first time the chain of hyphens
    % matched, with day(1000 - 1 - 1) stated as a fact.
    ace_lexicon([], _),
    forall(member(T, ["Nemo swims in a year.", "Nemo swims on a day.",
                      "Nemo swims from a year.", "The lead of Well-3 is 18 until a day."]),
           ( ace_read(T, R), assertion(R = unread(_, unstated, _)) )).

test(sentences_each_give_their_statements) :-
    % Catches a text of two sentences read as its first alone, or two
    % equal values given to one owner: each noun keeps its own owner.
    reads("The date of Buran-flight is 1988. The date of Energia-launch is 1987.",
          [fact(date(buran_flight, 1988)), fact(date(energia_launch, 1987))]),
    reads("The date of Buran-flight is 1988. The date of Energia-launch is 1988.",
          [fact(date(buran_flight, 1988)), fact(date(energia_launch, 1988))]).

test(a_name_the_notebook_gives_comes_back_as_it_is) :-
    % Catches a notebook's entity renamed on the way back: the lexicon
    % names energia as Energia-rocket, so it reads as energia.
    ace_lexicon([pn_sg('Energia-rocket', energia, neutr)], _),
    ace_read("The date of Energia-rocket is 1987.", read(_, [fact(date(energia, 1987))], _)).

test(ace_that_states_nothing_is_unread_and_prose_is_not_ace) :-
    % Catches a reading of part of a text, which would state less than
    % it says, or prose taken for ACE.
    ace_lexicon([], _),
    ace_read("There is a flight.", unread(_, unnamed, _)),
    ace_read("Buran-flight quickly follows Energia-launch.", unread(_, unstated, _)),
    ace_read("Buran flew once, unmanned, on 15 November 1988.", not_ace(_)).

test(each_statement_is_written_as_the_command_text_for_it) :-
    % Catches a sum written without its brackets, which reads back as
    % another sum, or a string written without its quotes.
    ace_lexicon([], _),
    ace_read_text("If the income is X and the rent is Y and the food is Z then the rest is X - (Y + Z).",
                  words([], []), read(_, [said(rule, R)], _)),
    assertion(R == "rest(A):-box(income, B), box(rent, C), box(food, D), A is B-(C+D)"),
    ace_read_text("The label of Buran-flight is \"Buran's flight\".", words([], []), read(_, [said(fact, F)], _)),
    assertion(F == "label(buran_flight, \"Buran's flight\")").

test(a_box_a_rule_defines_is_the_rule_value) :-
    % Catches a rule for the box it reads (refused as recursive), or "the
    % rest" read as the box where a rule, of the world or of the same
    % text, defines it, so a constraint on it never fires.
    ace_lexicon([], _),
    ace_read("It is false that the rest is smaller than 0.", words([rest], []), read(_, [W], _)),
    assertion(W == constraint((rest('$VAR'(0)), '$VAR'(0) < 0))),
    ace_read("It is false that the rest is smaller than 0.", words([], []), read(_, [B], _)),
    assertion(B == constraint((box(rest, '$VAR'(0)), '$VAR'(0) < 0))),
    ace_read("Council says in 2023 that the rest is 5.", words([rest], []), read(_, Said, _)),
    assertion(Said == [claim("Council", rest(5)), claim("Council", holds_at(rest(5), 2023)),
                       fact(said_at("Council", rest(5), 2023))]),
    ace_read("If the income is X then the rest is X - 1. It is false that the rest is smaller than 0.",
             read(_, [_, C], _)),
    assertion(C == constraint((rest('$VAR'(2)), '$VAR'(2) < 0))).

test(a_question_asks_for_its_answer_or_whether) :-
    % Catches a question read as a statement, the wrong referent taken
    % for the answer, a plural ("which animals") not read as its kind, or
    % a yes-or-no question given an answer variable.
    reads("What is an animal?", [question('$VAR'(0), animal('$VAR'(0)))]),
    reads("Who swims?", [question('$VAR'(0), swim('$VAR'(0)))]),
    reads("Which animals swim?", [question('$VAR'(0), (animal('$VAR'(0)), swim('$VAR'(0))))]),
    reads("What is the date of Buran-flight?", [question('$VAR'(0), date(buran_flight, '$VAR'(0)))]),
    reads("Is Nemo an animal?", [question(none, animal(nemo))]),
    reads("Does Nemo swim?", [question(none, swim(nemo))]).

test(a_plural_after_are_is_asked_as_its_singular) :-
    % Catches "Which things are animals?" left not ACE (ACE has no plural
    % after "are"), "thing" asked as a kind no fact states, or a statement
    % respelled: "Nemo and Dory are animals" is not one animal.
    reads("Which things are animals?", [question('$VAR'(0), animal('$VAR'(0)))]),
    reads("Which animals are birds?", [question('$VAR'(0), (animal('$VAR'(0)), bird('$VAR'(0))))]),
    ace_lexicon([], _),
    ace_read("Nemo and Dory are animals and Bubbles is a fish.", not_ace(_)),
    ace_read("Which things are blorbs?", not_ace(_)).

test(a_question_of_a_box_asks_for_its_value) :-
    % Catches "What is the income?" read as a kind, income(X), where the
    % world has the box: ACE gives "the" and "an" alike.
    ace_lexicon([], _),
    ace_read("What is the income?", words([], [income]), read(_, [Q], _)),
    assertion(Q == question('$VAR'(0), box(income, '$VAR'(0)))).

:- dynamic animal/1, label/2.
animal(nemo).
animal(dory).

test(a_questions_text_is_a_goal_that_gives_the_answer) :-
    % Catches answers left unsorted, kept twice, or not joined; no answer
    % not said as none; or whether not answered yes or no. The text
    % is run as the memex runs it: read back, then called.
    ace_lexicon([], _),
    ace_read_text("What is an animal?", words([], []), read(_, [said(question, Which)], _)),
    answer_of(Which, A1),
    assertion(A1 == 'dory, nemo'),
    ace_read_text("Is Nemo an animal?", words([], []), read(_, [said(question, Whether)], _)),
    answer_of(Whether, A2),
    assertion(A2 == yes),
    ace_read_text("Is Bubbles an animal?", words([], []), read(_, [said(question, Not)], _)),
    answer_of(Not, A3),
    assertion(A3 == no),
    retractall(animal(_)),
    ace_read_text("What is an animal?", words([], []), read(_, [said(question, None)], _)),
    answer_of(None, A4),
    assertion(A4 == none),
    assertz(animal(nemo)), assertz(animal(dory)).

test(an_answer_is_shown_by_its_label) :-
    % Catches an answer shown as its Prolog name where it has a label, or
    % answers without labels lost, or sorted by kind of term rather than
    % by their text.
    ace_lexicon([], _),
    assertz(label(nemo, "Nemo the clownfish")),
    ace_read_text("What is an animal?", words([], []), read(_, [said(question, Which)], _)),
    answer_of(Which, A),
    retractall(label(_, _)),
    assertion(A == 'Nemo the clownfish, dory').

%   The answer a question's goal text gives, called in this module.
answer_of(Text, Answer) :-
    term_string(Goal, Text, [variable_names(Names)]),
    memberchk('Answer'=Answer, Names),
    call(Goal).

:- end_tests(ace_read).
