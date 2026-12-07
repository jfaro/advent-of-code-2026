{ pkgs }:
with pkgs;
let
  run = largest:
    let
      input = lib.readFile ../inputs/day1_input.txt;

      # Get all lines in input.
      idsStrRaw = lib.splitString "\n" input;

      # Remove empty strings.
      idsStr = lib.filter (id: id != "") idsStrRaw;

      # Get map of counts.
      entriesById = lib.groupBy lib.id idsStr;
      counts = lib.mapAttrs (_: lib.length) entriesById;

      # Sort the IDs from most to least frequent.
      entries = lib.mapAttrsToList (id: count: { inherit id count; }) counts;
      sorted = lib.sort (a: b: (if largest then (a.count > b.count) else (b.count > a.count))) entries;

      # Multiply the three most frequent IDs.
      topIds = map (entry: lib.toInt entry.id) (lib.take 3 sorted);
      solution = lib.foldl' builtins.mul 1 topIds;
    in
    solution;
in
{
  part-1 = run true;
  part-2 = run false;
}
