{ pkgs }:
let
  # Strings print verbatim, and every other value prints as JSON.
  render = value: if builtins.isString value then value else builtins.toJSON value;

  # Create formatted output for a solution
  formatSolution = { day, part, solution }: ''
    day ${toString day} (part ${toString part})
    ${render solution}
  '';

  # Create output content.
  output = pkgs.lib.concatMapStringsSep "\n" formatSolution (import ./solutions.nix {
    inherit pkgs;
  });
in
pkgs.writeShellScriptBin "solutions" ''
  cat ${pkgs.writeText "solutions.txt" output}
''
