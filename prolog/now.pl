:- encoding(utf8).
/** <module> "Now", "today", weekdays and months, read on the day of a text

Each of these words is read on the day it was written: the latest day
of its own characters, each of which an entry wrote, on the local day of
that entry's seal, or today for an entry not yet sealed (docs/design.md
§ Granules of time).

"Now" and "today" are not ACE (measured; § More of time, Now). Before APE
reads a text, each of them outside a string is respelled as its day: "on
2026-12-04", or the day alone after "from", "until", "before" or
"after", which then give a span as they do for any day. At the start of
a sentence, "On 2026-12-04" is not ACE (measured), so a sentence that
starts with "Now" still does not read, and only "now" and "today" in
lower case are respelled.

A weekday after "on", "from", "until", "before" or "after" is respelled
as the latest such day on or before its day, and a month after "in" or
one of those four as the latest such month that starts on or before it:
written on Thursday 2026-12-17, "on Tuesday" is "on 2026-12-15" and "in
March" is "in 2026-03". APE is unchanged.
*/

:- module(now, [dated_text/4, text_days/3]).

:- use_module(library(apply)).
:- use_module(library(lists)).
:- use_module(library(pairs), [pairs_keys_values/3]).
:- use_module(calendar, [calendar_month/2, iso_text/2]).

%!  text_days(+Asked, +Text:string, -Days) is det.
%   The day each character of Text was written on, one day for each, or
%   none. Asked is none; a day, date(Y, M, D), or today, the computer's
%   local date, for every character; or days(Runs), each run Start-When
%   giving the characters from Start, counted from 0, up to the next run
%   the day When: a day, today, or sealed(Date), the local day of a
%   seal's date, ISO 8601 in UTC (docs/design.md § Granules of time).
text_days(none, _, none) :- !.
text_days(days(Runs), Text, Days) :- !,
    string_length(Text, N),
    from_0(Runs, N),
    run_days(Runs, N, Days).
text_days(Asked, Text, Days) :-
    string_length(Text, N),
    run_days([0-Asked], N, Days).

%   Runs that cover a text start at 0; only the empty text has none.
from_0([0-_|_], _) :- !.
from_0([], 0) :- !.
from_0(Runs, _) :- domain_error(runs_from_0, Runs).

run_days([], _, []).
run_days([Start-When|Runs], N, Days) :-
    (   Runs = [Next-_|_] -> true ; Next = N ),
    Length is Next - Start,
    must_be(nonneg, Length),
    written_day(When, Day),
    length(Own, Length), maplist(=(Day), Own),
    run_days(Runs, N, More),
    append(Own, More, Days).

%   The local day of a time of writing.
written_day(today, date(Y, M, D)) :- !,
    get_time(Stamp),
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), local).
written_day(sealed(Date), date(Y, M, D)) :- !,
    parse_time(Date, iso_8601, Stamp),
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), local).
written_day(date(Y, M, D), date(Y, M, D)).

%!  dated_text(+Text:string, +Days, -Dated:string, -DatedDays) is det.
%   Text with each "now", "today", weekday and month outside a string
%   respelled on the day it was written, the latest of the Days of its
%   characters, and the day of each character of Dated; with Days none,
%   Text as it is and none.
dated_text(Text, none, Text, none) :- !.
dated_text(Text, Days, Dated, DatedDays) :-
    string_chars(Text, Cs),
    pieces(Cs, Pieces),
    foldl(dated_piece, Pieces, Parts, Days-none, _),
    pairs_keys_values(Parts, Strings, DayLists),
    atomic_list_concat(Strings, A),
    atom_string(A, Dated),
    append(DayLists, DatedDays).

%   A piece as it is written on the day of its characters, the days of
%   the characters it is written as, and the days and the word left for
%   the next piece.
dated_piece(Piece, Part-PartDays, Days0-Before, Days-After) :-
    piece_text(Piece, Text),
    string_length(Text, N),
    length(Own, N),
    append(Own, Days, Days0),
    max_member(Day, Own),
    respelled(Day, Piece, Part, Before, After),
    (   Part == Text
    ->  PartDays = Own
    ;   string_length(Part, K), length(PartDays, K), maplist(=(Day), PartDays)
    ).

piece_text(word(W), W).
piece_text(string(S), S).
piece_text(other(S), S).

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
