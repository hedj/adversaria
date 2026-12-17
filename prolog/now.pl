:- encoding(utf8).
/** <module> "Now", "today", weekdays and months, read on the day of a text

"Now" and "today" are not ACE (measured; docs/design.md § More of time,
Now). Before APE reads a text, each of them outside a string is respelled
as the day the text is read: "on 2026-12-04", or the day alone after
"from", "until", "before" or "after", which then give a span as they do
for any day. At the start of a sentence, "On 2026-12-04" is not ACE
(measured), so a sentence that starts with "Now" still does not read, and
only "now" and "today" in lower case are respelled.

A weekday after "on", "from", "until", "before" or "after" is respelled
as the latest such day on or before the day the text is read, and a
month after "in" or one of those four as the latest such month that
starts on or before it (§ Granules of time): on Thursday 2026-12-17,
"on Tuesday" is "on 2026-12-15" and "in March" is "in 2026-03". APE is
unchanged.
*/

:- module(now, [dated_text/3, reading_day/2]).

:- use_module(library(apply)).
:- use_module(library(lists)).
:- use_module(calendar, [calendar_month/2, iso_text/2]).

%!  reading_day(+Asked, -Day) is det.
%   The day a text is read on: Asked, if it is date(Y, M, D) or none; for
%   today, the computer's local date.
reading_day(today, date(Y, M, D)) :- !,
    get_time(Stamp),
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), local).
reading_day(Day, Day).

%!  dated_text(+Text:string, +Day, -Dated:string) is det.
%   Text with each "now", "today", weekday and month outside a string
%   respelled on Day, date(Y, M, D); with Day none, Text as it is.
dated_text(Text, none, Text) :- !.
dated_text(Text, Day, Dated) :-
    string_chars(Text, Cs),
    pieces(Cs, Pieces),
    foldl(respelled(Day), Pieces, Parts, none, _),
    atomic_list_concat(Parts, A),
    atom_string(A, Dated).

%   A text's pieces: each word (letters, digits, hyphens, underscores),
%   each string from its double quote to the next, and each other
%   character.
pieces([], []) :- !.
pieces(['"'|Cs], [string(S)|Ps]) :- !,
    (   append(In, ['"'|Rest], Cs) -> append(In, ['"'], Closed) ; Closed = Cs, Rest = [] ),
    string_chars(S, ['"'|Closed]),
    pieces(Rest, Ps).
pieces([C|Cs], [word(W)|Ps]) :- word_char(C), !,
    word_chars(Cs, More, Rest),
    string_chars(W, [C|More]),
    pieces(Rest, Ps).
pieces([C|Cs], [other(S)|Ps]) :-
    string_chars(S, [C]),
    pieces(Cs, Ps).

word_chars([C|Cs], [C|More], Rest) :- word_char(C), !, word_chars(Cs, More, Rest).
word_chars(Cs, [], Cs).

word_char(C) :- char_type(C, alnum), !.
word_char('-').
word_char('_').

%   A piece as it is written on Day, given the word before it (Before),
%   and the word it leaves as the word before the next.
respelled(Day, word(W), Part, Before, W) :- !,
    (   dated_word(W, Before, Day, Dated) -> Part = Dated ; Part = W ).
respelled(_, string(S), S, _, none) :- !.
respelled(_, other(S), S, Before, Before).

%   A word as it is written on Day after the word Before, if it names a
%   time: "now" or "today", a weekday or a month.
dated_word(W, Before, Day, Part) :- memberchk(W, ["now", "today"]), !, day_phrase(Before, Day, Part).
dated_word(W, Before, Day, Part) :- weekday_part(W, Before, Day, Part), !.
dated_word(W, Before, Day, Part) :- month_part(W, Before, Day, Part).

weekday_part(W, Before, Day, Part) :-
    weekday(W, N),
    memberchk(Before, ["on", "from", "until", "before", "after"]),
    latest_weekday(Day, N, Weekday),
    iso_text(Weekday, Part).

month_part(W, Before, Day, Part) :-
    month(W, M),
    memberchk(Before, ["in", "from", "until", "before", "after"]),
    latest_month(Day, M, Month),
    iso_text(Month, Part).

day_phrase(Before, Day, Written) :-
    memberchk(Before, ["from", "until", "before", "after"]), !,
    iso_text(Day, Written).
day_phrase(_, Day, Phrase) :- iso_text(Day, Written), string_concat("on ", Written, Phrase).

weekday("Monday", 1).    weekday("Tuesday", 2).  weekday("Wednesday", 3).
weekday("Thursday", 4).  weekday("Friday", 5).   weekday("Saturday", 6).
weekday("Sunday", 7).

month(Name, M) :-
    string_lower(Name, Lower), Lower \== Name,
    atom_string(Month, Lower), calendar_month(Month, M),
    sub_string(Name, 1, _, 0, Rest), string_lower(Rest, Rest).

%   The latest day of weekday N (Monday 1) on or before Day.
latest_weekday(date(Y, M, D), N, Weekday) :-
    day_of_the_week(date(Y, M, D), Today),
    Back is (Today - N) mod 7,
    D1 is D - Back,
    date_time_stamp(date(Y, M, D1, 0, 0, 0, 0, -, -), Stamp),
    stamp_date_time(Stamp, date(Y1, M1, Dd, _, _, _, _, _, _), 'UTC'),
    Weekday = date(Y1, M1, Dd).

%   The latest month M that starts on or before Day.
latest_month(date(Y, M0, _), M, date(Year, M)) :-
    (   M =< M0 -> Year = Y ; Year is Y - 1 ).
