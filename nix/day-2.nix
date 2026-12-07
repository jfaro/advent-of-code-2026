{ pkgs }:
with pkgs;
let
  run =
    let
      input = lib.readFile ../inputs/day_2.txt;

      goals = lib.stringToCharacters (lib.trim input);

      # Map each color to its index on the ring.
      ring = lib.stringToCharacters "roygbv";
      ringIndices = lib.listToAttrs (lib.imap0 (index: color: lib.nameValuePair color index) ring);

      n = lib.length ring;

      # Walk forward to the goal, taking a full lap if already on it.
      step = { position, distance }: goal:
        let
          target = ringIndices.${goal};
        in
        {
          position = target;
          distance = distance + lib.mod (target + n - position - 1) n + 1;
        };

      solution = (lib.foldl' step { position = 0; distance = 0; } goals).distance;
    in
    solution;
in
{
  part-1 = run;
}
