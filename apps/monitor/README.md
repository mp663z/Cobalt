# Monitor

Shows what the reader is doing: which applications are running, how hard
each one is working the processor, and how much memory it holds. It refreshes
once a second.

- **Processes**: every running application, sorted by CPU, memory, PID or
  application. Tap the active sort again to reverse it. A row is named by the
  application the runtime started the process for, and the reader's own
  processes, which belong to no application, are listed as System: a process
  chooses its own name, so the runtime reports the id it launched instead and
  sends no name at all. CPU on a row is a share of one core, so an
  application using both cores of a two-core reader shows 200%.
- **CPU**: use of the whole processor and of each core, the core count, load
  averages, and uptime.
- **Memory**: memory in use and available, swap when there is any, and the
  three applications holding the most.

**Pause** on the top bar holds the screen still, which is kinder to an e-ink
panel than a redraw every second. Nothing is read while the app is in the
background.

It is read-only: it cannot stop or change a process.

## How it reads the system

Apps cannot open `/proc`, so this uses the `system-monitor` capability. The
runtime reads the kernel's counters and returns a snapshot (up to 256
processes), naming each process by the application it started it for. Use is
measured between two snapshots, so the first one shows no use. The simulator
returns a made-up set of processes.

Device-unverified: not yet run on a physical reader, so the real refresh cost
of a one second cadence on glass is not known.
