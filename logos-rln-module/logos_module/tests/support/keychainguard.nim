## The keychain guard (plan §8, recheck §11.3; Fable's review §12.4) [IMPL]. On macOS the crate's
## keychain backend runs the real `/usr/bin/security`, and `remember_keystore_password` writes
## through it. A multi-user Nix install builds as `_nixbld<N>` users, which have no login
## keychain, so a suite run there never touches the owner's. That is a property of how the
## suites are run, so each one checks it before anything else: on macOS it refuses to start
## unless its effective user is a named Nix build user.
##
## The effective user is the test, not a build's environment variable, which a development
## shell sets too while it runs as the owner. It refuses a single-user Nix install (the build
## runs as the invoking user) and an install with build ids but no named build users.

when defined(macosx):
  import std/[posix, strutils]

  proc buildUser(): string =
    ## The effective user's name when it is a Nix build user, else "".
    let pw = getpwuid(geteuid())
    if pw.isNil or pw.pw_name.isNil:
      return ""
    let name = $pw.pw_name
    const prefix = "_nixbld"
    if name.len > prefix.len and name.startsWith(prefix) and
        name[prefix.len .. ^1].allCharsInSet(Digits):
      name
    else:
      ""

  proc requireBuildUser*() =
    ## Ends the process, naming why, unless the effective user is a Nix build user.
    if buildUser().len == 0:
      let pw = getpwuid(geteuid())
      let who = if pw.isNil or pw.pw_name.isNil: $geteuid() else: $pw.pw_name
      try:
        stderr.writeLine(
          "rln_module's suites run on macOS only inside a Nix build, as a `_nixbld` user " &
            "(the crate's keychain backend runs the real /usr/bin/security); this one runs as " &
            who & ". Run them with `nix build …#checks.<system>.<suite>`."
        )
      except IOError:
        discard
      quit(2)

else:
  proc requireBuildUser*() =
    ## Linux has no keychain backend in the crate (keychain.rs `Unavailable`).
    discard
