{ shltPkgs }:
{
  config,
  pkgs,
  lib,
  ...
}:
let
  cfg = config.programs.shlt;
in
{
  options.programs.shlt = {
    enable = lib.mkEnableOption "Schedule Pray for Indonesia";
    systemd = {
      enable = lib.mkEnableOption "a systemd user service for shlt";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ shltPkgs ];
    systemd.user = lib.mkIf cfg.systemd.enable (
      let
        shltChecker = pkgs.writeShellApplication {
          name = "shlt_checker";
          runtimeInputs = [
            shltPkgs
            pkgs.libnotify
          ];
          text = builtins.readFile ../scripts/shlt_checker.sh;
        };
      in
      {
        services.shlt = {
          Unit = {
            Description = "Shlt - Prayer Schedule Notifier";
            After = [ "graphical-session.target" ];
          };
          Service = {
            Type = "oneshot";
            ExecStart = "${shltChecker}/bin/shlt_checker";
          };
        };

        timers.shlt = {
          Unit = {
            Description = "Check schedule prayer every 2 minutes";
          };

          Timer = {
            OnBootSec = "1m";
            OnUnitActiveSec = "2m";
            Persistent = true;
          };

          Install = {
            WantedBy = [ "timers.target" ];
          };
        };
      }
    );
  };
}
