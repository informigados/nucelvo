# Compatibility

| Platform | Validation status |
| --- | --- |
| Windows 11 x64 | Tested on physical hardware with a standard user account |
| Windows 10 22H2 x64 | Compatibility testing pending. |
| Ubuntu 24.04 LTS x86_64 | Source build tested in a VM under X11 and Wayland, including language and theme changes, charts, export formats, and virtual Ethernet. Physical hardware and distribution packages remain pending. |
| macOS on Apple Silicon | The desktop builds and initial system, CPU, and memory collector tests pass in GitHub Actions. Interactive validation and packaging remain pending. |

Nucelvo reads system, CPU, memory, motherboard, graphics, and storage information through the operating system. It monitors CPU and memory usage and shows additional sensor readings when the system exposes them. Hardware, firmware, drivers, and permissions determine which readings are available.

| Reading | Windows | Linux |
| --- | --- | --- |
| CPU and memory usage | Native Windows counters | Kernel counters |
| Passive memory diagnostics | Latest recognized Windows Memory Diagnostic event retained in the System log | Corrected and uncorrected error counters from EDAC memory controllers when exposed |
| CPU cache inventory | Native L1, L2, and L3 topology totals when available, with WMI fallback for L2 and L3 | Cache information exposed for the first logical CPU |
| CPU vendor ID, family, model ID, stepping, and instruction extensions | CPUID and runtime feature detection on x86-64 | CPUID and runtime feature detection on x86-64 |
| Physical core topology | Native core and thread masks. Shows cores with multiple logical processors and a breakdown when Windows reports distinct efficiency classes. WMI supplies the physical core count if native topology is unavailable. | Core count reported by kernel topology |
| Live clock frequencies | Graphics and memory clocks on supported NVIDIA GPUs | CPUFreq policy readings and graphics and memory clocks exposed by AMD hwmon |
| Temperature | Firmware ACPI zones where exposed and compatible NVIDIA GPUs through their graphics driver | Linux hardware monitoring interfaces |
| GPU usage, VRAM used, fan speed, and power | Compatible NVIDIA GPUs through their graphics driver | Readings exposed by Linux hardware monitoring interfaces |
| Power source, system battery, charge, and charging status | Windows power status, aggregated by the operating system | System power supplies and individual batteries exposed by the kernel |
| Drive health | Native NVMe health logs and ATA SMART where the Windows storage driver exposes them | Optional smartmontools integration when `smartctl` is installed and permitted to read the device |
| Active display resolution and refresh rate | Windows desktop display settings | Pending |
| Physical Ethernet and Wi-Fi adapters | Windows IP Helper status, negotiated link speeds, and cumulative traffic | Kernel interfaces and counters. Link speed is shown when the driver exposes it. |
| Live network traffic | Combined receive and send rates from connected Ethernet and Wi-Fi adapters | Combined receive and send rates from connected Ethernet and Wi-Fi adapters with kernel counters |

Windows NVIDIA readings were verified on a GeForce GTX 1060 6GB. The driver supplies GPU fan speed as a percentage of its maximum and power in watts. An ACPI thermal zone represents a firmware-defined part of the system. A processor package temperature requires a source that identifies the processor package.

When multiple adapters expose live sensors, the selector in **Graphics** controls the live panel, its chart, and the GPU tiles in **Overview**. The Graphics inventory still lists every detected adapter. NVIDIA UUIDs, when available, identify sensors internally. Exports keep file-local sensor numbers. The physical multi-adapter workflow remains pending validation.

The **System** screen captures power and battery information with the inventory. Select **Refresh inventory** to take a new reading. Charge and charging status appear when a system battery is detected.

The **Storage** screen records health readings when inventory is captured. Power-on hours are cumulative. SSD endurance used is the manufacturer's estimate of rated endurance consumed. It can exceed 100% and does not predict a failure date. An absent alert only means that the device did not report a warning in that capture.

Windows health readings were verified on the WD Black SN750 SE NVMe and the Seagate ST1000DX002-2DV162 and Toshiba MK5065GSX SATA hard drives. ATA hours, temperature, and sector counts on Windows use model-specific decoding for those two SATA models. Other ATA models may expose a failure alert, and unsupported or restricted drives show unavailable readings. USB bridges and RAID controllers may hide health data.

On Linux, the application uses `smartctl` in common system locations when present. Linux health readings require OS access to the drive. A sleeping drive may omit readings. The helper is supplied separately by the system.

The initial macOS collector reads the OS version and build, model, uptime, total and per-logical CPU usage, and memory usage. Hardware coverage for graphics, storage, networking, power, and temperature requires additional validation and platform providers.

The **Sensors** screen shows the state of each reading. A gap in the chart indicates a period without readings. Report formats and source-build instructions are listed in the [README](../README.md).

Choose **Record CSV** in Sensors and select a new file to record sensor readings as they arrive. Filters affect the view. The CSV contains the collected sensors, with UTC timestamps, file-local IDs, units, sources, and reading states. Pausing monitoring pauses the recording. **Stop recording** finishes pending writes. The history chart keeps its 15-minute window during longer recordings.

In Sensors, select a second reading in the comparison menu to overlay its history on the same scale. The menu lists sensors with the same unit as the primary reading. Use the selector color markers to identify each curve. Session minimum, maximum, and average refer to the primary reading.

Use **Reset statistics** to clear all session minimums, maximums, and averages. New valid samples start the aggregates again. Current readings, chart history, and CSV recording are preserved.

Live tiles display utilization on a 0–100% track when the reading is valid and within that range. Temperature, power, memory use in bytes, and network speed can show a locally scaled one-minute trend when there are enough samples. The flame identifies a thermal reading. Device warnings come from reported hardware status, such as a drive health alert.

Select **Frequencies** in Sensors to view live clocks and their session minimum, current, maximum, and average values. A Linux CPUFreq policy can cover several logical processors. A hardware reading describes the current frequency obtained from hardware. A driver reading describes the frequency reported by the scaling driver and may reflect its last request.

The **Memory diagnostics** section shows results at inventory capture time. On Windows, it reports the most recent matching event retained in the System log, including canceled and incomplete tests. On Linux, it sums each counter across the discovered EDAC controllers when they all expose that counter. Missing records, unavailable counters and measured zero are separate states. These readings come from existing operating system records and counters.

Live network rates measure traffic across the connected physical adapters and include local network traffic. Rates are sampled about once per second. A change in the connected adapters, a pause, or a counter reset can leave a gap in the chart. Sensor reports use generic rate labels.

The CPU model ID is the numeric model from the x86 CPUID signature. Instruction extensions show the capabilities detected at runtime, including operating system support where required. A virtual machine can expose a different signature or feature set from its host.

Windows efficiency classes are relative to the system. A higher class represents higher performance and lower energy efficiency. Heterogeneous counts have automated coverage with simulated processor groups and remain pending validation on hybrid hardware. [Microsoft processor topology reference](https://learn.microsoft.com/windows/win32/api/winnt/ns-winnt-processor_relationship)

When the GitHub API is unavailable, Nucelvo 1.0.0 can check the official latest stable release page and open GitHub for a manual update. In-app installation on Windows requires metadata with the installer size and SHA-256.
