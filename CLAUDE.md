# RZap: notes for Claude Code

## Git workflow

- Do all work in progress on the branch `claude/zen-mayer-rmfcmh`, in every
  session, whatever branch the session was started on. Commit and push there.
- Update `main` only after the work is complete **and** the project owner has
  confirmed it (for example after testing the CI-built `.deb` on Linux Mint).
  Never push to `main` without that confirmation.
- The repository uses SHA-256 object format. A clone made with the wrong
  format is empty; clone again with plain `git clone`, which detects it.
