solution :- read_file_to_string('day2/input.txt', S0, []),
   normalize_space(string(S), S0),
   string_chars(S, C),
   foldl(next_color, C, r-0, _-Summe),
   writeln(Summe).

next_color(To, Color0-Acc0, To-Acc) :-
    sub_atom(roygbv, Start, 1, _, Color0),
    sub_atom(roygbv, End,   1, _, To),
    Dist is (End - Start - 1) mod 6 + 1,
    Acc is Acc0 + Dist.
