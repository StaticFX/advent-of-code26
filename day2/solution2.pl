solution(Solution) :- read_file_to_string('day2/input.txt', S0, []),
  normalize_space(string(S), S0),
  string_chars(S, C),
  length(C, N),
  (member(X, [o,y,g,b,v]), memberchk(X, C)
  ->  sub_atom(roygbv, P, 1, _, X),
      B is 6 - P
  ;   B = 0
  ),
  Solution is 6 * N - B.
