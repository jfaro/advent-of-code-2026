# Solutions are listed in the order they are printed.
{ pkgs }:
[
  { day = 1; part = 1; solution = (import ./day-1.nix { inherit pkgs; }).part-1; }
  { day = 1; part = 2; solution = (import ./day-1.nix { inherit pkgs; }).part-2; }
]
