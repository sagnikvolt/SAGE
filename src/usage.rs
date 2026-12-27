//! How much of the computer the wallpaper itself uses: graphics, processor and memory.
use std::time::Instant;
use windows::core::Result;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
#[cfg(target_arch = "x86_64")]
use windows::Win32::System::WindowsProgramming::QueryProcessCycleTime;

/// How often a new reading is taken.
const EVERY: f32 = 1.0;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reading {
    /// Percentages of the whole computer. The graphics driver may not tell the first one.
    pub gpu: Option<f32>,
    pub cpu: f32,
    pub memory: f32,
    pub megabytes: u32,
}

/// Work done by this program so far, and by one processor core that never rests, in the same unit.
/// Counted in processor cycles: Windows' usual times move in steps of 16 ms, more than a wallpaper needs in a second.
#[cfg(target_arch = "x86_64")]
fn cpu_time() -> (u64, u64) {
    let mut cycles = 0;
    unsafe {
        let _ = QueryProcessCycleTime(GetCurrentProcess(), &mut cycles);
        (cycles, std::arch::x86_64::_rdtsc())
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn cpu_time() -> (u64, u64) {
    use windows::Win32::Foundation::FILETIME;
    let [mut made, mut ended, mut kernel, mut user] = [FILETIME::default(); 4];
    let number = |t: FILETIME| (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64;
    unsafe {
        let _ = GetProcessTimes(GetCurrentProcess(), &mut made, &mut ended, &mut kernel, &mut user);
        (number(kernel) + number(user), number(GetSystemTimeAsFileTime()))
    }
}

/// Memory that only this program uses, as Task Manager shows it, in bytes.
fn memory() -> usize {
    let mut m = PROCESS_MEMORY_COUNTERS_EX2::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS_EX2>() as u32;
    let mut old = PROCESS_MEMORY_COUNTERS::default();
    unsafe {
        if GetProcessMemoryInfo(GetCurrentProcess(), (&mut m as *mut PROCESS_MEMORY_COUNTERS_EX2).cast(), size).is_ok() {
            return m.PrivateWorkingSetSize;
        }
        // Windows versions before 22H2
        let _ = GetProcessMemoryInfo(GetCurrentProcess(), &mut old, size_of::<PROCESS_MEMORY_COUNTERS>() as u32);
    }
    old.WorkingSetSize
}

pub fn total_memory() -> u64 {
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    unsafe {
        let _ = GlobalMemoryStatusEx(&mut m);
    }
    m.ullTotalPhys.max(1)
}

/// Turns the running totals into one reading a second.
pub struct Meter {
    since: Instant,
    cpu: (u64, u64),
    cores: f32,
    total: u64,
    /// What it was last. Nothing until the current scene has run for a moment.
    pub reading: Option<Reading>,
}

impl Meter {
    pub fn new() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as f32;
        Meter { since: Instant::now(), cpu: cpu_time(), cores, total: total_memory(), reading: None }
    }

    /// Starts again, after a pause: time without drawing must not count.
    pub fn restart(&mut self, timer: &mut GpuTimer) {
        self.since = Instant::now();
        self.cpu = cpu_time();
        timer.take(1.0);
    }

    /// Takes a reading if it is time for one.
    pub fn update(&mut self, timer: &mut GpuTimer) {
        let seconds = self.since.elapsed().as_secs_f32();
        if seconds < EVERY {
            return;
        }
        let (used, all) = cpu_time();
        let cpu = used.saturating_sub(self.cpu.0) as f32 / all.saturating_sub(self.cpu.1).max(1) as f32 / self.cores * 100.0;
        let gpu = timer.take(seconds).map(|busy| busy * 100.0);
        self.restart(timer);
        // Halfway to the new value, so that the bars do not jump about
        let calm = |old: f32, new: f32| (old + (new - old) * 0.5).clamp(0.0, 100.0);
        let old = self.reading;
        let bytes = memory();
        self.reading = Some(Reading {
            gpu: gpu.map(|g| calm(old.and_then(|o| o.gpu).unwrap_or(g), g)).or(old.and_then(|o| o.gpu)),
            cpu: calm(old.map_or(cpu, |o| o.cpu), cpu),
            memory: (bytes as f64 / self.total as f64 * 100.0) as f32,
            megabytes: (bytes >> 20) as u32,
        });
    }
}

/// Measures how long the graphics card works on a picture. One picture at a time; the others count as much on average.
#[derive(Default)]
pub struct GpuTimer {
    queries: Option<[ID3D11Query; 3]>, // the clock's speed, the start, the end
    measuring: bool,
    waiting: bool,
    pictures: u32,
    measured: u32,
    seconds: f64,
    /// About how many seconds one picture takes, and how many were measured for that.
    recent: (f32, u32),
}

impl GpuTimer {
    pub fn new(device: &ID3D11Device) -> Self {
        let query = |kind| -> Result<ID3D11Query> {
            let mut query = None;
            unsafe { device.CreateQuery(&D3D11_QUERY_DESC { Query: kind, MiscFlags: 0 }, Some(&mut query))? };
            Ok(query.unwrap())
        };
        let queries = (|| {
            Ok::<_, windows::core::Error>([
                query(D3D11_QUERY_TIMESTAMP_DISJOINT)?, query(D3D11_QUERY_TIMESTAMP)?, query(D3D11_QUERY_TIMESTAMP)?,
            ])
        })();
        GpuTimer { queries: queries.ok(), ..Default::default() }
    }

    pub fn begin(&mut self, context: &ID3D11DeviceContext) {
        self.pictures += 1;
        self.collect(context);
        if let (Some([speed, start, _]), false) = (&self.queries, self.waiting) {
            unsafe {
                context.Begin(speed);
                context.End(start);
            }
            self.measuring = true;
        }
    }

    pub fn end(&mut self, context: &ID3D11DeviceContext) {
        if let (Some([speed, _, end]), true) = (&self.queries, self.measuring) {
            unsafe {
                context.End(end);
                context.End(speed);
            }
            self.measuring = false;
            self.waiting = true;
        }
    }

    /// Adds the last measurement, if the graphics card has finished it.
    fn collect(&mut self, context: &ID3D11DeviceContext) {
        let (Some([speed, start, end]), true) = (&self.queries, self.waiting) else { return };
        // "Not ready yet" is no error here; it only leaves these as they are.
        let (mut s, mut a, mut b) = (D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default(), 0u64, 0u64);
        let flags = D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32;
        let read = unsafe {
            context.GetData(speed, Some((&mut s as *mut D3D11_QUERY_DATA_TIMESTAMP_DISJOINT).cast()), size_of_val(&s) as u32, flags)
                .and_then(|_| context.GetData(start, Some((&mut a as *mut u64).cast()), 8, flags))
                .and_then(|_| context.GetData(end, Some((&mut b as *mut u64).cast()), 8, flags))
        };
        if read.is_err() {
            self.waiting = false;
        } else if s.Frequency != 0 && a != 0 && b != 0 {
            self.waiting = false;
            if !s.Disjoint.as_bool() && b >= a {
                let took = (b - a) as f64 / s.Frequency as f64;
                self.seconds += took;
                self.measured += 1;
                let (old, n) = self.recent;
                self.recent = (old + (took as f32 - old) / (n + 1).min(20) as f32, n + 1);
            }
        }
    }

    /// How long a picture takes, once enough of them were measured. A very slow card is noticed sooner.
    pub fn picture(&self) -> Option<f32> {
        let (seconds, n) = self.recent;
        (n >= if seconds > 0.06 { 6 } else { 24 }).then_some(seconds)
    }

    /// For another scene, or another size.
    pub fn forget(&mut self) {
        self.recent = (0.0, 0);
        self.waiting = false; // what is still on its way was the old one
    }

    /// The part of the last `elapsed` seconds that the graphics card was busy, and starts counting again.
    pub fn take(&mut self, elapsed: f32) -> Option<f32> {
        let busy = (self.measured > 0).then(|| (self.seconds / self.measured as f64) as f32 * self.pictures as f32 / elapsed);
        (self.pictures, self.measured, self.seconds) = (0, 0, 0.0);
        busy
    }
}
