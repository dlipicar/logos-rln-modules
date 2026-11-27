# lez_rln_module's switches [IMPL]: the locked packages and the SDK, from nimble.paths
# (written by core's nim-derivation.nix in a Nix build; `nix build …#dev-paths` for a
# checkout), and nothing else: the memory manager and the build mode are each build's own
# (nix/module.nix).
when withDir(thisDir(), system.fileExists("nimble.paths")):
  include "nimble.paths"
