{ pkgs }:
[
  { day = 1; part = 1; solution = (import ./day-1.nix { inherit pkgs; }).part-1; }
  { day = 1; part = 2; solution = (import ./day-1.nix { inherit pkgs; }).part-2; }
  { day = 2; part = 1; solution = (import ./day-2.nix { inherit pkgs; }).part-1; }
  { day = 2; part = 2; solution = (import ./day-2.nix { inherit pkgs; }).part-2; }
  { day = 3; part = 1; solution = (import ./day-3.nix { inherit pkgs; }).part-1; }
]
