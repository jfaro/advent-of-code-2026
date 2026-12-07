{ pkgs }:
with pkgs;
let
  input = lib.readFile ../inputs/day2_input.txt;

  goals = lib.stringToCharacters (lib.trim input);

  # Map each color to its index on the ring.
  ring = lib.stringToCharacters "roygbv";
  ringIndices = lib.listToAttrs (lib.imap0 (index: color: lib.nameValuePair color index) ring);

  n = lib.length ring;

  # Order the goals to maximize distance by grouping equal colors while walking
  # the ring backwards from the start.
  rearrange = lib.sortOn (goal: lib.mod (n - ringIndices.${goal}) n);

  # Total distance traveled by following the goals.
  distance = goals:
    let
      # Walk forward to the goal, taking a full lap if already on it.
      step = { position, distance }: goal:
        let
          target = ringIndices.${goal};
        in
        {
          position = target;
          distance = distance + lib.mod (target + n - position - 1) n + 1;
        };

    in
    (lib.foldl' step { position = 0; distance = 0; } goals).distance;
in
{
  part-1 = distance goals;
  part-2 = distance (rearrange goals);
}
