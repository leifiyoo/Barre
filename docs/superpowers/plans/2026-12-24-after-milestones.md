# After the milestones

Date: 2026-12-24. All ten milestones are built. This is what stands between
that and a release, in order. Later features come last.

## Where things stand

- `main` has everything.
- There is no remote. CI has never run.
- Barre has sent from Gmail to iCloud with real accounts. Why the first test
  mail did not arrive is unexplained.
- An agent reviewed the drawing of newsletters and PDFs. It found no way out of
  the sandbox and no request nobody asked for. Its eight findings are fixed or
  written down in `docs/security.md`.
- Only agents have reviewed the code.

## 1. Solid ground (no owner needed)

- [x] All checks pass on `pond-look`. Merge it into `main`.
- [x] Security review of `crates/page`, the worker and the files and links
      added since milestone 9, against `docs/security.md`. Fix findings, each
      with its test.
- [x] A fuzz target for `barre_page::draw`. Run every target for 10 minutes on
      this computer. No crash. `draw` managed only 1,819 mails in that time, so
      the nightly run matters.
- [x] Measure memory and time with many newsletters and large PDFs open one
      after the other. Nothing grows: the window stays between 106 and 120 MB
      over 230 opened mails. A newsletter takes 50 ms, a page of a PDF of 45 MB
      150 ms.
- [x] Make the documents true: README status, `docs/privacy.md`,
      `docs/security.md`, open boxes in the older plans.
- [x] Build the installer from `main`. The first one has no Google client, so
      Gmail needs an app password in it. The C code in it still names paths of
      the computer that built it. Remove them before publishing.

## 2. A week of use (owner)

- [ ] Use Barre daily with iCloud and Gmail. Every problem becomes a test and a
      fix.
- [ ] Listen to Narrator, look at a Windows contrast theme, type with an input
      method.
- [ ] Install, update and uninstall on a clean Windows (another PC or a VM).

No new features in this week.

## 3. Publish (owner decides each step)

- [ ] Check the name "Barre" against trademarks (DPMA, EUIPO) and crates.io.
- [ ] Before the repository goes public: the history holds no personal mail
      address or home path (checked 2026-12-24). The author name in the commits
      becomes public.
- [ ] Create the GitHub repository, private at first. Run `fuzz.yml` by hand
      only while it is private: six targets need 3 hours a night, more than
      the free minutes allow. CI runs for the first time. Fix what fails.
- [ ] Make the update key and set the repository variables, as in
      `docs/release.md`. Builds without the key cannot update themselves, so
      the first public installer is installed by hand.
- [ ] Publish 0.1.0 as early software. README keeps "not audited".
- [ ] Code signing. [SignPath Foundation](https://signpath.org/terms.html) signs
      open source for free once a release exists. It needs multi-factor login,
      a "Code signing policy" section and builds from source, and the
      certificate names SignPath Foundation. Paid choice: a certificate of
      one's own, for example Certum Open Source. Check the price then.
- [ ] Ask for an outside security review.

## 4. Later

After real use, what people miss comes first. The spec lists: filters and
snooze, then PGP (1.1), JMAP, macOS and Linux. Microsoft sign-in needs an Entra
app. Google needs verification past 100 users.
