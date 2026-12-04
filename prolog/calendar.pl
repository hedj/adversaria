:- encoding(utf8).
/** <module> The months, and the runs of days that times cover

The reader reads a month's name as a time, and the reasoner compares a
month with a day (docs/design.md § Time); both take the months from here.
Both also take from here the run of days that a year, a day or a span
covers (§ More of time), by which times are ordered and compared, and
which two times are apart.
*/

:- module(calendar, [calendar_month/2, time_run/3, time_ends/3, normal_time/2, times_apart/2]).

%!  calendar_month(?Month:atom, ?Number:integer) is nondet.
%   A month's name in lower case, and its number, January 1.
calendar_month(january, 1).   calendar_month(february, 2).  calendar_month(march, 3).
calendar_month(april, 4).     calendar_month(may, 5).       calendar_month(june, 6).
calendar_month(july, 7).      calendar_month(august, 8).    calendar_month(september, 9).
calendar_month(october, 10).  calendar_month(november, 11). calendar_month(december, 12).

%!  time_run(+T, -Start:integer, -End:integer) is semidet.
%   The days that a year, a day or a span covers: from day Start up to,
%   and not including, day End. An open end lies beyond any day written.
%   Fails for a month of no year, and for past, which have no order.
time_run(Y, S, E) :- integer(Y), !, day_number(date(Y, 1, 1), S), Y1 is Y + 1, day_number(date(Y1, 1, 1), E).
time_run(date(Y, M, D), S, E) :- !, day_number(date(Y, M, D), S), E is S + 1.
time_run(span(From, Until), S, E) :- span_start(From, S), span_end(Until, E).

span_start(open, -1000000000) :- !.
span_start(T, S) :- time_run(T, S, _).

span_end(open, 1000000000) :- !.
span_end(T, E) :- time_run(T, E, _).

%!  times_apart(+T1, +T2) is semidet.
%   Two times that cannot overlap: years, days or spans whose runs of
%   days do not overlap (docs/design.md § More of time), months that
%   differ, a month and a day in another. Any other two may coincide: a
%   year and a month, a span and a month, and past with anything.
times_apart(T1, T2) :- time_run(T1, S1, E1), time_run(T2, S2, E2), !, ( E1 =< S2 ; E2 =< S1 ).
times_apart(M1, M2) :- calendar_month(M1, _), calendar_month(M2, _), !, M1 \== M2.
times_apart(M, date(_, N, _)) :- calendar_month(M, K), !, K =\= N.
times_apart(date(_, N, _), M) :- calendar_month(M, K), !, K =\= N.

%!  time_ends(+T, -From, -Until) is semidet.
%   The span that a year, a day or a span is: it starts with From and
%   stops as Until begins. A year Y is from Y until Y + 1; a day, from
%   itself until the next day.
time_ends(Y, Y, Y1) :- integer(Y), !, Y1 is Y + 1.
time_ends(date(Y, M, D), date(Y, M, D), Next) :- !, next_day(date(Y, M, D), Next).
time_ends(span(From, Until), From, Until).

%!  normal_time(+T, -N) is det.
%   A span that covers the days of its start, written as its start: "from
%   2024 until 2025" is 2024. Any other time is itself.
normal_time(span(From, Until), From) :-
    From \== open,
    time_run(From, S, E),
    time_run(span(From, Until), S, E),
    !.
normal_time(T, T).

next_day(Day, Next) :-
    day_number(Day, N),
    N1 is N + 1,
    Stamp is N1 * 86400,
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), 'UTC'),
    Next = date(Y, M, D).

%   A day's number, counted from 1 January 1970.
day_number(date(Y, M, D), N) :-
    date_time_stamp(date(Y, M, D, 0, 0, 0, 0, -, -), Stamp),
    N is round(Stamp / 86400).
