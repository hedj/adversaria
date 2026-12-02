:- encoding(utf8).
/** <module> The months, by name and number

The reader reads a month's name as a time, and the reasoner compares a
month with a day (docs/design.md § Time); both take the months from here.
*/

:- module(calendar, [calendar_month/2]).

%!  calendar_month(?Month:atom, ?Number:integer) is nondet.
%   A month's name in lower case, and its number, January 1.
calendar_month(january, 1).   calendar_month(february, 2).  calendar_month(march, 3).
calendar_month(april, 4).     calendar_month(may, 5).       calendar_month(june, 6).
calendar_month(july, 7).      calendar_month(august, 8).    calendar_month(september, 9).
calendar_month(october, 10).  calendar_month(november, 11). calendar_month(december, 12).
