## The names of this process's threads, as the system reports them [IMPL]. The suites use them
## to show that a thread has ended: the crate names its workers (`rln-poller`, `rln-roots`,
## `rln-warm`), the scaffold its lanes (`lcn-fast-<i>`, `lcn-general-<i>`) and its ready thread
## (`lcn-ready`), and the shim its callback thread (`lcn-shim-callbacks`). Linux cuts a name to
## 15 bytes.

when defined(macosx):
  type
    MachPort = cuint
    ThreadExtendedInfo {.
      importc: "struct thread_extended_info", header: "<mach/mach.h>", bycopy
    .} = object
      pth_name: array[64, char]

  var
    threadExtendedInfo {.importc: "THREAD_EXTENDED_INFO", header: "<mach/mach.h>".}: cint
    threadExtendedInfoCount {.
      importc: "THREAD_EXTENDED_INFO_COUNT", header: "<mach/mach.h>"
    .}: cuint

  proc machTaskSelf(): MachPort {.importc: "mach_task_self", header: "<mach/mach.h>".}
  proc taskThreads(
    task: MachPort, list: pointer, count: pointer
  ): cint {.importc: "task_threads", header: "<mach/mach.h>".}
  proc threadInfo(
    thread: MachPort, flavor: cint, info: pointer, count: pointer
  ): cint {.importc: "thread_info", header: "<mach/mach.h>".}
  proc machPortDeallocate(
    task, name: MachPort
  ): cint {.importc: "mach_port_deallocate", header: "<mach/mach.h>".}
  proc vmDeallocate(
    task: MachPort, address, size: uint
  ): cint {.importc: "vm_deallocate", header: "<mach/mach.h>".}

  proc threadNames*(): seq[string] =
    var list: ptr UncheckedArray[MachPort]
    var n: cuint
    if taskThreads(machTaskSelf(), addr list, addr n) != 0:
      raiseAssert "task_threads failed"
    for i in 0 ..< int(n):
      var info: ThreadExtendedInfo
      var count = threadExtendedInfoCount
      if threadInfo(list[i], threadExtendedInfo, addr info, addr count) == 0:
        result.add $cast[cstring](addr info.pth_name[0])
      discard machPortDeallocate(machTaskSelf(), list[i])
    discard vmDeallocate(
      machTaskSelf(), cast[uint](list), uint(n) * uint(sizeof(MachPort))
    )

elif defined(linux):
  import std/[os, strutils]

  proc threadNames*(): seq[string] =
    for kind, path in walkDir("/proc/self/task"):
      try:
        result.add readFile(path / "comm").strip
      except IOError:
        discard # the thread ended while we listed them

else:
  {.error: "threadnames: macOS and Linux only".}
