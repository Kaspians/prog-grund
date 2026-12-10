{
  pkgs,
  lib,
  config,
  inputs,
  ...
}:

{
  # https://devenv.sh/basics/
  env.GREET = "devenv";

  # https://devenv.sh/packages/
  packages = with pkgs; [
    git

    ## NOTE I think having them in $LD_LIBRARY_PATH is enough ?
    # ## for eframe/egui
    # clang llvmPackages.libclang
    # gtk3 libGL openssl
    # libxkbcommon wayland
    # libxcb libxcursor libxi libxrandr
  ];

  # ## for eframe/egui
  # env.LD_LIBRARY_PATH = lib.makeLibraryPath (
  #   with pkgs;
  #   [
  #     gtk3
  #     wayland
  #     libxkbcommon
  #     libGL
  #     openssl
  #     libxcb
  #   ]
  # );

  # https://devenv.sh/languages/
  languages = {
    python = {
      enable = true;
      package = pkgs.python3.withPackages (ps: [
        # ps.numpy
        ps.tkinter
      ]);
      venv.enable = true;
      uv = {
        enable = true;
        sync = {
          enable = true;
          allGroups = true;
        };
      };
    };
    rust = {
      enable = true;
      components = [
        "rustc"
        "cargo"
        "rustfmt"
        "rust-analyzer"

        "clippy"
        # "miri"
      ];
    };
  };

  # https://devenv.sh/processes/
  # processes.dev.exec = "${lib.getExe pkgs.watchexec} -n -- ls -la";

  # https://devenv.sh/services/
  # services.postgres.enable = true;

  # https://devenv.sh/scripts/
  scripts.hello.exec = ''
    echo hello from $GREET
  '';

  # https://devenv.sh/basics/
  enterShell = ''
    hello         # Run scripts directly
    git --version # Use packages
  '';

  # https://devenv.sh/tasks/
  # tasks = {
  #   "myproj:setup".exec = "mytool build";
  #   "devenv:enterShell".after = [ "myproj:setup" ];
  # };

  # https://devenv.sh/tests/
  enterTest = ''
    echo "Running tests"
    git --version | grep --color=auto "${pkgs.git.version}"
  '';

  treefmt = {
    enable = true;
    config.programs = {
      nixfmt.enable = true;
      ruff-format.enable = true;
      prettier.enable = true;
    };
  };

  # https://devenv.sh/git-hooks/
  git-hooks.hooks = {
    treefmt.enable = true;
  };

  # See full reference at https://devenv.sh/reference/options/
}
