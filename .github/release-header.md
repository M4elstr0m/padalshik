**padalshik** lists the CVEs affecting a host: its system packages, applications and language packages. It only reads from the audited host.

Install with `install.sh` (Linux, macOS) or `install.ps1` (Windows): they check the download, put `padalshik` on your PATH and add a menu entry. Or unpack the archive for your platform and run `padalshik scan`. Check a download with `sha256sum -c checksums.txt`. Use it only on systems you are authorized to audit.
