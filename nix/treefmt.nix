{ ... }:
{
  # Formatter configuration
  projectRootFile = "../flake.nix"; # marks the root of the repo

  programs = {
    nixfmt.enable = true;

    rustfmt.enable = true;

    prettier.enable = true; # for markdown

    ruff-format.enable = true; # for Python
  };

  settings.formatter = {
    nixfmt.exclues = [ "target" ];
    prettier.excludes = [ ];
  };
}
