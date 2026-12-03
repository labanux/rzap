# RZap: notes for Claude Code

## Git workflow

- Do all work in progress on the branch `claude/zen-mayer-rmfcmh`, in every
  session, whatever branch the session was started on. Commit and push there.
- Update `main` only after the work is complete **and** the project owner has
  confirmed it (for example after testing the CI-built `.deb` on Linux Mint).
  Never push to `main` without that confirmation.
- The repository uses SHA-256 object format. A clone made with the wrong
  format is empty; clone again with plain `git clone`, which detects it.

## Documentation

- `docs/COMPAT_TEST.md` is the TODO list: its checklist rows marked ⏳ (not
  yet tested) or ❌ (failing) are the open work. Update it when the owner
  reports test results or when a fix lands (fixed items stay "needs
  confirming" until the owner confirms them on Mint).
- Keep `README.md` current with every change: new features and improvements
  under **Features**, and anything that doesn't work or isn't supported under
  **Known Limitations**.
