:- encoding(utf8).
/** <module> Clock times, read as the minute or the second of their day

A clock time is not ACE: APE fails at "12 PM" and at "12 : 0" (measured;
docs/design.md § Granules of time). Before APE reads a text, each clock
time outside a string is respelled as its day with its hour and minute
after it, and its second if one is written: "at 12PM on 2026-12-15" and
"on 2026-12-15 at 12PM" are both "on 2026-12-15-12-0", which APE reads
as a chain of subtractions and the reader reads as the minute date(2026,
12, 15, 12, 0). A clock time after "from", "until", "before" or "after"
keeps that word: "from 9AM on 2026-12-15" is "from 2026-12-15-9-0". In
"from 9AM until 5PM on 2026-12-15", and in "on 2026-12-15 from 9AM until
5PM", both clock times are of that day. A clock time with no day is of
the day the text is read on, if it is read on one. APE is unchanged.

A clock time is an hour with AM or PM (12PM, 12 PM, 12:30PM), or an hour
and its minutes on the 24-hour clock (14:30, 14:30:15). 12AM is the
first hour of the day, and 12PM is noon.
*/

:- module(clock, [clocked_text/3]).

:- use_module(library(lists)).
:- use_module(calendar, [iso_text/2]).

%!  clocked_text(+Text:string, +Day, -Clocked:string) is det.
%   Text with each clock time respelled as one time with its day: the
%   day written beside it, or else Day, date(Y, M, D); with Day none, a
%   clock time with no day is left as it is.
clocked_text(Text, Day, Clocked) :-
    string_codes(Text, Cs),
    clocked(Cs, Day, 0' , Out),
    string_codes(Clocked, Out).

%   The codes Cs as clocked on Day, given the code before them.
clocked([], _, _, []).
clocked([0'"|Cs], Day, _, Out) :- !,
    (   append(In, [0'"|Rest], Cs)
    ->  append([0'"|In], [0'"], String)
    ;   String = [0'"|Cs], Rest = []
    ),
    clocked(Rest, Day, 0'", Out0),
    append(String, Out0, Out).
clocked([C|Cs], Day, Before, Out) :-
    (   \+ word_code(Before),
        phrase(timed(Day, Phrase), [C|Cs], Rest)
    ->  last(Phrase, Last),
        clocked(Rest, Day, Last, Out0),
        append(Phrase, Out0, Out)
    ;   Out = [C|Out0],
        clocked(Cs, Day, C, Out0)
    ).

%   A clock time, or two that bound a span, as times of their day.
timed(_, Out) --> one_clock(Out), !.
timed(_, Out) --> two_clocks(Out), !.
timed(Day, Out) --> bare_clock(Day, Out).

%   A clock time and its day, in either order, as one time after its
%   word.
one_clock(Out) -->
    ( clock_then_day(Word, Fields, Day) ; day_then_clock(Word, Day, Fields) ),
    ended,
    { joined(Word, Day, Fields, Out) }.

clock_then_day(Word, Fields, Day) --> clock_phrase(Word, Fields), spaces, "on", spaces, day(Day).

%   A clock time after its word.
clock_phrase(Word, Fields) --> clock_word(Word), spaces, clock(Fields).

day_then_clock(Word, Day, Fields) -->
    day_word(Word), spaces, day(Day), spaces, "at", spaces, clock(Fields).

%   "From" one clock time "until" or "before" another, with one day for
%   both, written after them or before them.
two_clocks(Out) -->
    ( clocks_then_day(Stop, Start, End, Day) ; day_then_clocks(Day, Stop, Start, End) ),
    ended,
    { joined(from, Day, Start, From), joined(Stop, Day, End, Until),
      append([From, ` `, Until], Out) }.

clocks_then_day(Stop, Start, End, Day) -->
    "from", spaces, clock(Start), spaces, stop_word(Stop), spaces, clock(End),
    spaces, "on", spaces, day(Day).

day_then_clocks(Day, Stop, Start, End) -->
    "on", spaces, day(Day), spaces,
    "from", spaces, clock(Start), spaces, stop_word(Stop), spaces, clock(End).

stop_word(until) --> "until".
stop_word(before) --> "before".

%   A clock time with no day, as a time of Day; none, with no Day, as
%   iso_text/2 writes no day for none.
bare_clock(Day, Out) -->
    clock_phrase(Word, Fields), ended,
    { iso_text(Day, Text), joined(Word, Text, Fields, Out) }.

joined(Word, Day, Fields, Out) :-
    atomic_list_concat(Fields, '-', Clock),
    format(codes(Out), "~w ~s-~w", [Word, Day, Clock]).

clock_word(on) --> "at".
clock_word(Word) --> span_word(Word).

day_word(on) --> "on".
day_word(Word) --> span_word(Word).

span_word(from) --> "from".
span_word(until) --> "until".
span_word(before) --> "before".
span_word(after) --> "after".

%   A day as ISO 8601 writes it, as written.
day(Day) -->
    digits(Y), { length(Y, 4) }, "-", digits(M), { short(M) }, "-", digits(D), { short(D) },
    { append([Y, `-`, M, `-`, D], Day) }.

short(Ds) :- length(Ds, N), between(1, 2, N).

%   A clock time's fields: its hour on the 24-hour clock, its minute, and
%   its second if one is written.
clock(Fields) --> hour(H0), minutes(MinSec), meridiem_fields(H0, MinSec, Fields).

minutes([Min|Sec]) --> ":", two(Min), seconds(Sec).
minutes([]) --> [].

seconds([S]) --> ":", two(S), !.
seconds([]) --> [].

meridiem_fields(H0, MinSec, [H|MS]) -->
    optional_space, meridiem(Half), !,
    { between(1, 12, H0), hour_of(Half, H0, H), ( MinSec == [] -> MS = [0] ; MS = MinSec ) }.
meridiem_fields(H0, [Min|Sec], [H0, Min|Sec]) --> { between(0, 23, H0) }.

hour_of(am, 12, 0) :- !.
hour_of(am, H, H).
hour_of(pm, 12, 12) :- !.
hour_of(pm, H0, H) :- H is H0 + 12.

meridiem(am) --> "AM".
meridiem(am) --> "am".
meridiem(pm) --> "PM".
meridiem(pm) --> "pm".

hour(H) --> digits(Ds), { short(Ds), number_codes(H, Ds) }.

two(N) --> digits(Ds), { length(Ds, 2), number_codes(N, Ds), N =< 59 }.

digits([D|Ds]) --> digit(D), digits(Ds).
digits([D]) --> digit(D).

digit(D) --> [D], { code_type(D, digit) }.

spaces --> " ", optional_space.

optional_space --> " ", !, optional_space.
optional_space --> [].

%   The end of a time: no letter, digit, hyphen or underscore follows.
ended([], []).
ended([C|Cs], [C|Cs]) :- \+ word_code(C).

word_code(C) :- code_type(C, alnum), !.
word_code(0'-).
word_code(0'_).
