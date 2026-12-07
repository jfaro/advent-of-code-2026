{ pkgs }:
with pkgs;
let
  input = lib.readFile ../inputs/day3_input.txt;

  # Rows of the map, each a list of characters.
  grid = map lib.stringToCharacters (lib.splitString "\n" (lib.trim input));

  h = lib.length grid;
  w = lib.length (lib.head grid);

  isTree = r: c: lib.elemAt (lib.elemAt grid r) c == "#";

  # Number of squares with top-left corner at (r, c).
  numSquares= r: c:
    let
      sides = lib.range 1 (lib.min (h - r) (w - c) - 1);
      isSquare = s: isTree r (c + s) && isTree (r + s) c && isTree (r + s) (c + s);
    in
    lib.count isSquare sides;

  countRow = r:
    lib.foldl' (total: c: if isTree r c then total + numSquares r c else total)
      0
      (lib.range 0 (w - 1));
in
{
  part-1 = lib.foldl' (total: r: total + countRow r) 0 (lib.range 0 (h - 1));
}
