# Open questions

1. Where should the remote live (GitHub, public or private)? Default: stay local.
2. May I pull Docker images (debian, ubuntu, alpine, rockylinux, almalinux) to test
   collectors? Default: no downloads.
3. May I add rustup targets and a musl or cross toolchain for static builds?
   The current binary needs the build machine's glibc or newer. The release
   script needs them too (agent/RELEASING.md); nothing is installed for you.
4. Do you have Windows (which versions?), macOS and Raspberry Pi hosts to test on?
   Which come first? Default: Windows first.
5. A scan sends package names and versions to OSV. Is that acceptable on pentest
   targets? Default: yes, with the offline workflow (`inventory --json` on the
   target, `scan --inventory` elsewhere) for when it is not.
6. When should `dev` go to `main`? Default: only when you say.
7. License: MIT (LICENSE), changed from PolyForm Internal Use on 2026-12-09.
12. Match legacy Windows (XP, Vista, 7, Server 2008) by service pack and
    edition against NVD, instead of only by build number? Needed for the OS
    itself to be checked on those systems; applications already work.
11. Which of the showcase features (STATE, chat of 2026-12-05) to build first?
9. Is there a reachable machine (and which OS) to test `--host` for real?
8. Run with `sudo` to include `/root` and other users' homes? Default: your choice per
   scan, the tool only warns.
13. A binary-safe way to read raw file bytes on a remote Windows or macOS
    host, for Go module detection (`host.read_file` is Local-only; no
    PowerShell per ADR 0002, no writing on the remote host per the
    read-only rule)? Needed to lift that one limit; low priority until
    someone actually scans Go binaries remotely on either platform.
14. Sign releases (minisign or cosign) so `upgrade` can verify more than
    a checksum shipped in the same release? Needs a key you keep.
15. Test `install.ps1` on a Windows machine and sign the binaries (SmartScreen,
    Gatekeeper)? Needs a Windows host and a code signing certificate.
