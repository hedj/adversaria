:- encoding(utf8).
/** <module> "Now" and "today", read as the day a text is read

"Now" and "today" are not ACE (measured; docs/design.md § More of time,
Now). Before APE reads a text, each of them outside a string is respelled
as the day the text is read: "on 2026-12-04", or the day alone after
"from", "until", "before" or "after", which then give a span as they do
for any day. APE is unchanged. At the start of a sentence, "On
2026-12-04" is not ACE (measured), so a sentence that starts with "Now"
still does not read, and only "now" and "today" in lower case are
respelled.
*/

:- module(now, [dated_text/3, reading_day/2]).

:- use_module(library(apply)).
:- use_module(library(lists)).

%!  reading_day(+Asked, -Day) is det.
%   The day a text is read on: Asked, if it is date(Y, M, D) or none; for
%   today, the computer's local date.
reading_day(today, date(Y, M, D)) :- !,
    get_time(Stamp),
    stamp_date_time(Stamp, date(Y, M, D, _, _, _, _, _, _), local).
reading_day(Day, Day).

%!  dated_text(+Text:string, +Day, -Dated:string) is det.
%   Text with each "now" and "today" outside a string respelled as Day,
%   date(Y, M, D); with Day none, Text as it is.
dated_text(Text, none, Text) :- !.
dated_text(Text, date(Y, M, D), Dated) :-
    format(string(Written), "~d-~|~`0t~d~2+-~|~`0t~d~2+", [Y, M, D]),
    string_chars(Text, Cs),
    pieces(Cs, Pieces),
    foldl(respelled(Written), Pieces, Parts, none, _),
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

%   A piece as it is written on the day Written, given the word before it
%   (Before), and the word it leaves as the word before the next.
respelled(Written, word(W), Part, Before, W) :- !,
    (   memberchk(W, ["now", "today"])
    ->  day_phrase(Before, Written, Part)
    ;   Part = W
    ).
respelled(_, string(S), S, _, none) :- !.
respelled(_, other(S), S, Before, Before).

day_phrase(Before, Written, Written) :-
    memberchk(Before, ["from", "until", "before", "after"]), !.
day_phrase(_, Written, Phrase) :- string_concat("on ", Written, Phrase).
