# The module's own paths: logos_module/nimble.paths (a checkout's dev-paths) and its generated types.
when withDir(thisDir(), system.fileExists("../../nimble.paths")):
  include "../../nimble.paths"
switch("path", thisDir() & "/../../generated")
