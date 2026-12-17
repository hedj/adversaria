:- encoding(utf8).
/** <module> The months, and the runs of seconds that times cover

The reader reads a month's name as a time, and the reasoner compares a
month with a day (docs/design.md § Time); both take the months from here.
Both also take from here the run of seconds that a year, a month of a
year, a day, a minute, a second or a span covers (§ More of time,
§ Granules of time), by which times are ordered and compared, and which
two times are apart.
*/

:- module(calendar, [calendar_month/2, time_run/3, time_ends/3, normal_time/2, times_apart/2,
                     time_month/2, iso_text/2]).

%!  calendar_month(?Month:atom, ?Number:integer) is nondet.
%   A month's name in lower case, and its number, January 1.
calendar_month(january, 1).   calendar_month(february, 2).  calendar_month(march, 3).
calendar_month(april, 4).     calendar_month(may, 5).       calendar_month(june, 6).
calendar_month(july, 7).      calendar_month(august, 8).    calendar_month(september, 9).
calendar_month(october, 10).  calendar_month(november, 11). calendar_month(december, 12).

%!  time_run(+T, -Start:integer, -End:integer) is semidet.
%   The seconds that a time covers: from second Start up to, and not
%   including, second End, counted from 1970 with no time zone, as every
%   time is the computer's local time. A year is an integer; a month of
%   a year date(Y, M); a day date(Y, M, D); a minute date(Y, M, D, H,
%   Min); a second date(Y, M, D, H, Min, S). Each covers the time over
%   which its last field stays the same. An open end of a span lies
%   beyond any time written. Fails for a month of no year, and for past,
%   which have no order.
time_run(span(From, Until), S, E) :- !, span_start(From, S), span_end(Until, E).
time_run(T, S, E) :-
    time_fields(T, Fields),
    fields_stamp(Fields, S),
    next_fields(Fields, Next),
    fields_stamp(Next, E).

span_start(open, -1000000000000000) :- !.
span_start(T, S) :- time_run(T, S, _).

span_end(open, 1000000000000000) :- !.
span_end(T, E) :- time_run(T, E, _).

%   The fields of a time, the year first; a year's are the year alone.
time_fields(Y, [Y]) :- integer(Y), !.
time_fields(T, Fields) :-
    compound(T),
    compound_name_arguments(T, date, Fields),
    length(Fields, N), memberchk(N, [2, 3, 5, 6]),
    maplist(integer, Fields).

%   The first second of the time whose fields are Fields. Fields past
%   their range carry, as date_time_stamp/2 allows: month 13 is January
%   of the next year.
fields_stamp(Fields, Stamp) :-
    length(Fields, N), length(Given, N),
    append(Given, Rest, [_, 1, 1, 0, 0, 0]),
    append(Fields, Rest, [Y, M, D, H, Min, S]),
    date_time_stamp(date(Y, M, D, H, Min, S, 0, -, -), Stamp0),
    Stamp is round(Stamp0).

next_fields(Fields, Next) :-
    append(Init, [Last], Fields),
    Last1 is Last + 1,
    append(Init, [Last1], Next).

%!  times_apart(+T1, +T2) is semidet.
%   Two times that cannot overlap: times whose runs of seconds do not
%   overlap (docs/design.md § More of time), months of no year that
%   differ, and a month of no year and a time in another month. Any other
%   two may coincide: a year and a month of no year, a span and a month
%   of no year, and past with anything.
times_apart(T1, T2) :- time_run(T1, S1, E1), time_run(T2, S2, E2), !, ( E1 =< S2 ; E2 =< S1 ).
times_apart(M1, M2) :- calendar_month(M1, _), calendar_month(M2, _), !, M1 \== M2.
times_apart(M, T) :- calendar_month(M, K), time_month(T, N), !, K =\= N.
times_apart(T, M) :- calendar_month(M, K), time_month(T, N), !, K =\= N.

%!  time_month(+T, -Month:integer) is semidet.
%   The month that a month of a year, a day, a minute or a second lies
%   in.
time_month(T, Month) :- time_fields(T, [_, Month|_]).

%!  time_ends(+T, -From, -Until) is semidet.
%   The span that a time is: it starts with From and stops as Until
%   begins. A year Y is from Y until Y + 1; a day, from itself until the
%   next day; a minute, until the next minute.
time_ends(span(From, Until), From, Until) :- !.
time_ends(T, T, Next) :-
    time_fields(T, Fields),
    length(Fields, N),
    next_fields(Fields, Over),
    fields_stamp(Over, Stamp),
    stamp_date_time(Stamp, date(Y, M, D, H, Min, S, _, _, _), 'UTC'),
    Sec is round(S),
    length(NextFields, N),
    append(NextFields, _, [Y, M, D, H, Min, Sec]),
    (   N =:= 1 -> Next = Y ; compound_name_arguments(Next, date, NextFields) ).

%!  normal_time(+T, -N) is det.
%   A span that covers the time of its start, written as its start:
%   "from 2024 until 2025" is 2024. Any other time is itself.
normal_time(span(From, Until), From) :-
    From \== open,
    time_run(From, S, E),
    time_run(span(From, Until), S, E),
    !.
normal_time(T, T).

%!  iso_text(+T, -Text:string) is det.
%   A day or a month of a year as ISO 8601 writes it: 2026-12-15, 2026-12.
iso_text(date(Y, M, D), Text) :- !, format(string(Text), "~d-~|~`0t~d~2+-~|~`0t~d~2+", [Y, M, D]).
iso_text(date(Y, M), Text) :- format(string(Text), "~d-~|~`0t~d~2+", [Y, M]).
