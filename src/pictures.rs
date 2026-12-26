//! The game's own vehicle pictures, read from its texture store at runtime.
//!
//! GTA VI keeps a studio picture of (almost) every vehicle in
//! `data/ttdb/ui/ttdb_ui.ttpf` as `GRID_SML_L_VEH_<MODEL>` (512x256,
//! mostly BC7) — the pictures its Progress > Vehicles page shows. Xenon
//! ships no picture and writes none: a worker thread opens that store
//! from the player's own game folder, decodes the pictures the carousel
//! asks for (bcpack-rs: RDS5 index, BCPack/zlib unpack, Gfx10 detile,
//! BC7/BC1 to RGBA), and hands
//! the pixels to the renderer, which uploads each one to an overlay canvas
//! once. Scrolling never waits on a decode, and a vehicle the game has no
//! picture of (or a store that cannot be found) falls back to a plain
//! text card instead of drawn art.
//!
//! Picture naming and the largest-store rule follow Kerosene's vehicle
//! pictures research (MIT); decoding is bcpack-rs (MIT OR Apache-2.0).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

/// One decoded vehicle picture, RGBA8 row-major, at most 256x128.
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// The texture name of a vehicle's picture in `ttdb_ui.ttpf`.
///
/// Most are `GRID_SML_L_VEH_<MODEL>`; a few are spelled with an underscore
/// or exist only as one of the model's presets.
pub fn texture_name(model: &str) -> String {
    match model {
        "italirsx" => "GRID_SML_L_VEH_ITALI_RSX".to_string(),
        "comet7" => "GRID_SML_L_VEH_COMET7_EXCON_MOTEL_SALTON_PRESET1".to_string(),
        "gauntlet5" => "GRID_SML_L_VEH_GAUNTLET5_EXCON_SHIPPINGCONTAINER_PRESET1".to_string(),
        "baller8" => "GRID_SML_L_VEH_BALLER8_UNIQUE_WASHINGTONBEACH_BLACK_PRESET1".to_string(),
        "cometretro" => "GRID_SML_L_VEH_COMET_RETRO".to_string(),
        "wymankitcar" => "GRID_SML_L_VEH_WYMAN_KITCAR".to_string(),
        "216cstreamer" => "GRID_SML_L_VEH_216C_STREAMER".to_string(),
        "tulip2" => "GRID_SML_L_VEH_TULIP2_CMP_S4S_IMPORTGARAGE_PRESET01".to_string(),
        "coastguard" => "GRID_SML_L_VEH_COASTGUARD_POLICE".to_string(),
        "polmav" => "GRID_SML_L_VEH_POLMAV_UNIQUE_POLICESPECIAL_PRESET1".to_string(),
        "digger" => "GRID_SML_L_VEH_DIGGER_BUCKET".to_string(),
        "taco" => "GRID_SML_L_VEH_TACO_TRUCK".to_string(),
        "inflatableflamingo" => "GRID_SML_L_VEH_FLAMINGO".to_string(),
        _ => format!("GRID_SML_L_VEH_{}", model.to_ascii_uppercase()),
    }
}

/// A texture's key in the store index: the low 64 bits of
/// MurmurHash3_x64_128 (seed 0) of the lower-case name. This is the same
/// hash the game keys vehicle models by (`tempesta` -> its model key).
pub fn name64(name: &str) -> u64 {
    const C1: u64 = 0x87c3_7b91_1142_53d5;
    const C2: u64 = 0x4cf5_ad43_2745_937f;
    let bytes: Vec<u8> = name.bytes().map(|b| b.to_ascii_lowercase()).collect();
    let (mut h1, mut h2) = (0u64, 0u64);
    let (blocks, tail) = bytes.as_chunks::<16>();
    for block in blocks {
        let mut k1 = u64::from_le_bytes(block[0..8].try_into().unwrap());
        let mut k2 = u64::from_le_bytes(block[8..16].try_into().unwrap());
        k1 = k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
        h1 ^= k1;
        h1 = h1.rotate_left(27).wrapping_add(h2);
        h1 = h1.wrapping_mul(5).wrapping_add(0x52dc_e729);
        k2 = k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
        h2 ^= k2;
        h2 = h2.rotate_left(31).wrapping_add(h1);
        h2 = h2.wrapping_mul(5).wrapping_add(0x3849_5ab5);
    }
    let (mut k1, mut k2) = (0u64, 0u64);
    for (i, &b) in tail.iter().enumerate().rev() {
        if i >= 8 {
            k2 ^= (b as u64) << (8 * (i - 8));
            if i == 8 {
                k2 = k2.wrapping_mul(C2).rotate_left(33).wrapping_mul(C1);
                h2 ^= k2;
            }
        } else {
            k1 ^= (b as u64) << (8 * i);
            if i == 0 {
                k1 = k1.wrapping_mul(C1).rotate_left(31).wrapping_mul(C2);
                h1 ^= k1;
            }
        }
    }
    h1 ^= bytes.len() as u64;
    h2 ^= bytes.len() as u64;
    h1 = h1.wrapping_add(h2);
    h2 = h2.wrapping_add(h1);
    fn fmix(mut k: u64) -> u64 {
        k ^= k >> 33;
        k = k.wrapping_mul(0xff51_afd7_ed55_8ccd);
        k ^= k >> 33;
        k = k.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
        k ^= k >> 33;
        k
    }
    h1 = fmix(h1);
    h2 = fmix(h2);
    h1.wrapping_add(h2)
}

const STORE_PARTS: [&str; 4] = ["data", "ttdb", "ui", "ttdb_ui.ttpf"];

/// Resolve `parts` under `root`, matching each component
/// case-insensitively: the game folder comes from a Windows-style layout
/// and its casing on a Linux filesystem is not guaranteed.
fn resolve_ci(root: &Path, parts: &[&str]) -> Option<PathBuf> {
    let mut current = root.to_path_buf();
    for part in parts {
        let exact = current.join(part);
        if exact.exists() {
            current = exact;
            continue;
        }
        let entries = std::fs::read_dir(&current).ok()?;
        let mut found = None;
        for entry in entries.flatten() {
            if entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(part)
            {
                found = Some(entry.path());
                break;
            }
        }
        current = found?;
    }
    Some(current)
}

/// Where the picture store can live under one game root: the main store,
/// plus a patch layer of the same name inside each `pack/<name>` folder.
/// The patch layers hold no vehicle pictures, so callers pick the largest.
/// `root` may also be the store file itself (an override pointing
/// straight at it).
fn stores_under(root: &Path, out: &mut Vec<PathBuf>) {
    if root
        .file_name()
        .is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case("ttdb_ui.ttpf"))
    {
        out.push(root.to_path_buf());
        return;
    }
    if let Some(store) = resolve_ci(root, &STORE_PARTS) {
        out.push(store);
    } else {
        // Keep the canonical path as a candidate too, so a store that
        // appears later (or a case-sensitive match resolve missed) is
        // still considered by size.
        out.push(root.join("data/ttdb/ui/ttdb_ui.ttpf"));
    }
    if let Some(pack_dir) = resolve_ci(root, &["pack"])
        && let Ok(packs) = std::fs::read_dir(&pack_dir)
    {
        for pack in packs.flatten() {
            if let Some(store) = resolve_ci(&pack.path(), &STORE_PARTS) {
                out.push(store);
            }
        }
    }
}

/// The largest existing store among `candidates` (the game's own store is
/// ~845 MB; pack patch layers are a few MB and have no vehicle pictures).
fn largest_store(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .filter_map(|p| {
            let len = std::fs::metadata(p).ok().filter(|m| m.is_file())?.len();
            (len > 0).then(|| (len, p.clone()))
        })
        .max_by_key(|(len, _)| *len)
        .map(|(_, p)| p)
}

/// Stores the running game itself has open or mapped, via `/proc/self`.
/// Whatever folder the title was launched from, its own files name it.
fn open_stores() -> Vec<PathBuf> {
    fn is_store(path: &Path) -> bool {
        let parts: Vec<String> = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().to_ascii_lowercase())
            .collect();
        parts.len() >= STORE_PARTS.len()
            && parts[parts.len() - STORE_PARTS.len()..]
                .iter()
                .map(String::as_str)
                .eq(STORE_PARTS.iter().copied())
    }
    let mut out = Vec::new();
    if let Ok(fds) = std::fs::read_dir("/proc/self/fd") {
        for fd in fds.flatten() {
            if let Ok(target) = std::fs::read_link(fd.path())
                && is_store(&target)
            {
                out.push(target);
            }
        }
    }
    if let Ok(maps) = std::fs::read_to_string("/proc/self/maps") {
        for line in maps.lines() {
            // The pathname is the last field and may contain spaces.
            if let Some(start) = line.find(" /") {
                let path = PathBuf::from(line[start + 1..].trim_end_matches(" (deleted)"));
                if is_store(&path) {
                    out.push(path);
                }
            }
        }
    }
    out
}

/// Find the game's `ttdb_ui.ttpf`: an explicit override first
/// (`XENON_GAME_DIR`, or a path in `<data_dir>/game_folder.txt`), then the
/// title folder the host reports (and a few folders above it), then the
/// files the game has open. The largest candidate wins, so a pack's patch
/// layer never shadows the real store.
pub fn find_store(title_dir: &str, data_dir: &str) -> Option<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(dir) = std::env::var("XENON_GAME_DIR")
        && !dir.is_empty()
    {
        stores_under(Path::new(&dir), &mut candidates);
    }
    if let Ok(text) = std::fs::read_to_string(Path::new(data_dir).join("game_folder.txt")) {
        let dir = text.trim();
        if !dir.is_empty() {
            stores_under(Path::new(dir), &mut candidates);
        }
    }
    if let Some(store) = largest_store(&candidates) {
        return Some(store);
    }

    candidates.clear();
    if !title_dir.is_empty() {
        let mut root = Some(Path::new(title_dir));
        for _ in 0..4 {
            let Some(dir) = root else { break };
            stores_under(dir, &mut candidates);
            root = dir.parent();
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        stores_under(&cwd, &mut candidates);
    }
    candidates.extend(open_stores());
    largest_store(&candidates)
}

/// Decode one vehicle's picture from an open store. Mip 1 (256x128) is
/// plenty for a card and half the pixels to upload; mip 0 when that is
/// all the texture has.
fn decode_picture(
    decoder: &mut bcpack::TextureDecoder<'_>,
    textures: &HashMap<u64, bcpack::ttpf::Texture>,
    model: &str,
) -> Result<Option<Picture>, String> {
    let key = name64(&texture_name(model));
    let Some(tex) = textures.get(&key) else {
        return Ok(None);
    };
    let mip = if tex.mips > 1 { 1 } else { 0 };
    let level = decoder.mip(tex, mip).map_err(|e| format!("{model}: {e}"))?;
    let (mode, signed) = bcpack::pixels::mode_from_dxgi(tex.dxgi)
        .ok_or_else(|| format!("{model}: unsupported picture format {}", tex.dxgi))?;
    let rgba = bcpack::pixels::blocks_to_rgba(
        mode,
        signed,
        &level.blocks,
        level.bw,
        level.bh,
        level.width as usize,
        level.height as usize,
    )
    .map_err(|e| format!("{model}: {e}"))?;
    Ok(Some(downscale(Picture {
        width: level.width,
        height: level.height,
        rgba,
    })))
}

/// Box-filter down to at most 256x128 (mip 0 is already there when a
/// texture has no mip 1).
fn downscale(pic: Picture) -> Picture {
    if pic.width <= 256 && pic.height <= 128 {
        return pic;
    }
    let factor = (pic.width.div_ceil(256))
        .max(pic.height.div_ceil(128))
        .max(1);
    let (w, h) = (pic.width / factor, pic.height / factor);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut sum = [0u32; 4];
            for dy in 0..factor {
                for dx in 0..factor {
                    let src = (((y * factor + dy) * pic.width + x * factor + dx) * 4) as usize;
                    for (c, s) in sum.iter_mut().enumerate() {
                        *s += pic.rgba[src + c] as u32;
                    }
                }
            }
            let dst = ((y * w + x) * 4) as usize;
            for (c, s) in sum.iter().enumerate() {
                rgba[dst + c] = (s / (factor * factor)) as u8;
            }
        }
    }
    Picture {
        width: w,
        height: h,
        rgba,
    }
}

enum Reply {
    Ready(String, Picture),
    Missing(String),
}

/// Asks a worker thread for vehicle pictures and collects the results.
/// The renderer calls [`PictureService::request`] for the cards on screen
/// and [`PictureService::poll`] once per frame; neither blocks.
pub struct PictureService {
    title_dir: String,
    data_dir: String,
    tx: Option<Sender<String>>,
    rx: Option<Receiver<Reply>>,
    worker: Option<std::thread::JoinHandle<()>>,
    closed: bool,
    requested: HashSet<String>,
    ready: HashMap<String, Picture>,
    missing: HashSet<String>,
    status: Arc<Mutex<Option<String>>>,
}

impl PictureService {
    pub fn new(title_dir: String, data_dir: String) -> Self {
        Self {
            title_dir,
            data_dir,
            tx: None,
            rx: None,
            worker: None,
            closed: false,
            requested: HashSet::new(),
            ready: HashMap::new(),
            missing: HashSet::new(),
            status: Arc::new(Mutex::new(None)),
        }
    }

    /// One line about the picture store, once the worker knows: where the
    /// pictures come from, or why there are none. For the mod log.
    pub fn status(&self) -> Option<String> {
        self.status.lock().ok().and_then(|s| s.clone())
    }

    pub fn is_missing(&self, model: &str) -> bool {
        self.missing.contains(model)
    }

    /// Take a decoded picture out, once. The renderer uploads it to a
    /// canvas and owns it from there.
    pub fn take(&mut self, model: &str) -> Option<Picture> {
        self.ready.remove(model)
    }

    /// Forget a model whose canvas was evicted, so asking again
    /// re-decodes its picture instead of showing a placeholder forever.
    pub fn forget(&mut self, model: &str) {
        self.requested.remove(model);
        self.missing.remove(model);
        self.ready.remove(model);
    }

    pub fn request(&mut self, model: &str) {
        if self.closed
            || self.ready.contains_key(model)
            || self.missing.contains(model)
            || !self.requested.insert(model.to_string())
        {
            return;
        }
        if self.tx.is_none() {
            self.spawn_worker();
        }
        if let Some(tx) = &self.tx
            && tx.send(model.to_string()).is_err()
        {
            self.missing.insert(model.to_string());
        }
    }

    pub fn poll(&mut self) {
        let Some(rx) = &self.rx else { return };
        while let Ok(reply) = rx.try_recv() {
            match reply {
                Reply::Ready(model, pic) => {
                    self.ready.insert(model, pic);
                }
                Reply::Missing(model) => {
                    self.missing.insert(model);
                }
            }
        }
    }

    /// Stop the worker thread (mod shutdown). Decoded pictures already
    /// handed out stay with the renderer.
    pub fn shutdown(&mut self) {
        self.closed = true;
        self.tx = None;
        self.rx = None;
        // Join, so the worker is never still running mod code if the
        // host unloads the library right after shutdown. One decode is
        // a few milliseconds; opening the store is the slow case.
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }

    fn spawn_worker(&mut self) {
        let (tx, rx) = std::sync::mpsc::channel::<String>();
        let (reply_tx, reply_rx) = std::sync::mpsc::channel::<Reply>();
        let title_dir = self.title_dir.clone();
        let data_dir = self.data_dir.clone();
        let status = Arc::clone(&self.status);
        let spawned = std::thread::Builder::new()
            .name("xenon-pictures".to_string())
            .spawn(move || worker(title_dir, data_dir, rx, reply_tx, status));
        match spawned {
            Ok(worker) => {
                self.tx = Some(tx);
                self.rx = Some(reply_rx);
                self.worker = Some(worker);
            }
            Err(e) => {
                if let Ok(mut s) = self.status.lock() {
                    *s = Some(format!("vehicle pictures off: cannot start worker ({e})"));
                }
            }
        }
    }
}

fn set_status(status: &Arc<Mutex<Option<String>>>, msg: String) {
    if let Ok(mut s) = status.lock() {
        *s = Some(msg);
    }
}

fn worker(
    title_dir: String,
    data_dir: String,
    rx: Receiver<String>,
    reply_tx: Sender<Reply>,
    status: Arc<Mutex<Option<String>>>,
) {
    let Some(path) = find_store(&title_dir, &data_dir) else {
        set_status(
            &status,
            "vehicle pictures off: data/ttdb/ui/ttdb_ui.ttpf not found under the game folder \
             (set XENON_GAME_DIR or put the game folder in game_folder.txt in Xenon's data dir)"
                .to_string(),
        );
        for model in rx {
            if reply_tx.send(Reply::Missing(model)).is_err() {
                return;
            }
        }
        return;
    };
    let store = match bcpack::ttpf::Store::open(&path) {
        Ok(store) => store,
        Err(e) => {
            set_status(
                &status,
                format!("vehicle pictures off: cannot open {} ({e})", path.display()),
            );
            for model in rx {
                if reply_tx.send(Reply::Missing(model)).is_err() {
                    return;
                }
            }
            return;
        }
    };
    let textures: HashMap<u64, bcpack::ttpf::Texture> = match store.textures() {
        Ok(list) => list.into_iter().map(|t| (t.hash, t)).collect(),
        Err(e) => {
            set_status(
                &status,
                format!(
                    "vehicle pictures off: no texture index in {} ({e})",
                    path.display()
                ),
            );
            for model in rx {
                if reply_tx.send(Reply::Missing(model)).is_err() {
                    return;
                }
            }
            return;
        }
    };
    // A pack patch layer opens fine but holds no vehicle pictures; say so
    // instead of leaving every card blank with no reason.
    let known = ["buccaneer", "chino", "deviant"]
        .iter()
        .filter(|m| textures.contains_key(&name64(&texture_name(m))))
        .count();
    if known == 0 {
        set_status(
            &status,
            format!(
                "vehicle pictures off: {} holds no vehicle pictures (a pack patch layer?)",
                path.display()
            ),
        );
    } else {
        set_status(&status, format!("vehicle pictures from {}", path.display()));
    }

    let window = bcpack::bc1::Window::default_table();
    let quads = bcpack::bc1::QuadTable::default_table();
    let mut decoder = bcpack::TextureDecoder::new(&store, &window, &quads);
    decoder.set_cache_capacity(32 * 1024 * 1024);
    let mut failures = 0u32;
    for model in rx {
        let reply = match decode_picture(&mut decoder, &textures, &model) {
            Ok(Some(pic)) => Reply::Ready(model, pic),
            Ok(None) => Reply::Missing(model),
            Err(e) => {
                failures += 1;
                if failures <= 3 {
                    set_status(&status, format!("vehicle picture failed: {e}"));
                }
                Reply::Missing(model)
            }
        };
        if reply_tx.send(reply).is_err() {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name64_matches_the_games_model_keys() {
        // Model keys from the SDK catalog: the same hash names textures.
        assert_eq!(name64("tempesta"), 0xC5DF_EB18_0225_A12A);
        assert_eq!(name64("stanierg2"), 0xBF0A_70C5_2349_C98F);
        assert_eq!(name64("buffalo"), 0x4A10_7770_FE63_D53A);
        // Case does not matter; the store keys the lower-case name.
        assert_eq!(
            name64("GRID_SML_L_VEH_TEMPESTA"),
            name64("grid_sml_l_veh_tempesta")
        );
        // Picture keys from the game's store index (Kerosene's research):
        // a direct name and two of the alias spellings.
        assert_eq!(name64(&texture_name("tempesta")), 0x853C_533A_0002_97C5);
        assert_eq!(name64(&texture_name("italirsx")), 0xA491_A453_BC5E_0D15);
        assert_eq!(name64(&texture_name("comet7")), 0xA994_EC7E_1DCB_1CEC);
    }

    #[test]
    fn texture_names_cover_the_catalog_exceptions() {
        assert_eq!(texture_name("tempesta"), "GRID_SML_L_VEH_TEMPESTA");
        assert_eq!(texture_name("italirsx"), "GRID_SML_L_VEH_ITALI_RSX");
        assert_eq!(
            texture_name("comet7"),
            "GRID_SML_L_VEH_COMET7_EXCON_MOTEL_SALTON_PRESET1"
        );
        assert_eq!(
            texture_name("gauntlet5"),
            "GRID_SML_L_VEH_GAUNTLET5_EXCON_SHIPPINGCONTAINER_PRESET1"
        );
        assert_eq!(
            texture_name("baller8"),
            "GRID_SML_L_VEH_BALLER8_UNIQUE_WASHINGTONBEACH_BLACK_PRESET1"
        );
    }

    #[test]
    fn largest_store_skips_patch_layers() {
        let dir = std::env::temp_dir().join(format!("xenon-pictures-test-{}", std::process::id()));
        let main = dir.join("data/ttdb/ui/ttdb_ui.ttpf");
        let patch = dir.join("pack/core/data/ttdb/ui/ttdb_ui.ttpf");
        std::fs::create_dir_all(main.parent().unwrap()).unwrap();
        std::fs::create_dir_all(patch.parent().unwrap()).unwrap();
        std::fs::write(&main, vec![0u8; 8192]).unwrap();
        std::fs::write(&patch, vec![0u8; 256]).unwrap();
        let mut candidates = Vec::new();
        stores_under(&dir, &mut candidates);
        assert_eq!(largest_store(&candidates), Some(main));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn store_path_resolves_case_insensitively() {
        let dir =
            std::env::temp_dir().join(format!("xenon-pictures-ci-test-{}", std::process::id()));
        let main = dir.join("Data/TTDB/UI/TTDB_UI.TTPF");
        std::fs::create_dir_all(main.parent().unwrap()).unwrap();
        std::fs::write(&main, vec![0u8; 4096]).unwrap();
        let mut candidates = Vec::new();
        stores_under(&dir, &mut candidates);
        assert_eq!(largest_store(&candidates), Some(main));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bc1_picture_format_is_supported() {
        // 58 of the catalog's pictures are BC7 (DXGI 98); tailgater2's is
        // BC1 (DXGI 71). Both must decode, not fall back to a text card.
        assert!(bcpack::pixels::mode_from_dxgi(98).is_some());
        assert!(bcpack::pixels::mode_from_dxgi(71).is_some());
    }

    /// A synthetic RDS5 store holding one stored (unpacked) BC7 texture
    /// named like a vehicle picture: the whole lookup + decode path,
    /// without the game's files.
    fn synthetic_store() -> Vec<u8> {
        // 512x256 BC7, 2 mips, tile mode 0: mip 0 is two 64 KiB tiles,
        // mip 1 one tile; the allocation is 192 KiB of virtual bytes.
        let vlen = 192 * 1024u64;
        let chunk_off = 256u64;
        let etpf_off = chunk_off + vlen;
        let mut data = vec![0u8; (etpf_off + 16 + 16 + 8) as usize];
        data[0..4].copy_from_slice(b"RDS5");
        data[4..8].copy_from_slice(&2u32.to_le_bytes()); // chunk + end sentinel
        data[8..12].copy_from_slice(&(vlen as u32).to_le_bytes());
        data[16..20].copy_from_slice(&((etpf_off >> 8) as u32).to_le_bytes());
        // Entry 0: stored chunk at chunk_off, virtual 0. Entry 1: the end.
        let entry = |off: u64, vstart: u64| {
            let a = ((off >> 8) & 0x3FF_FFFF) as u32 | (((vstart >> 12) & 3) as u32) << 30;
            let b = ((vstart >> 14) & 0xFFFFF) as u32;
            (a, b)
        };
        for (i, (off, vstart)) in [(chunk_off, 0), (etpf_off, vlen)].iter().enumerate() {
            let (a, b) = entry(*off, *vstart);
            data[0x18 + 8 * i..0x1C + 8 * i].copy_from_slice(&a.to_le_bytes());
            data[0x1C + 8 * i..0x20 + 8 * i].copy_from_slice(&b.to_le_bytes());
        }
        // ETPF index: one texture, hash of the Tempesta picture name.
        let e = etpf_off as usize;
        data[e..e + 4].copy_from_slice(b"ETPF");
        data[e + 8..e + 12].copy_from_slice(&1u32.to_le_bytes());
        let d0: u32 = (512 - 1) | ((256 - 1) << 14) | (2 << 28);
        let d1: u32 = (98 << 3) | (1 << 21); // BC7_UNORM, 2D, tile mode 0
        data[e + 16..e + 20].copy_from_slice(&d0.to_le_bytes());
        data[e + 20..e + 24].copy_from_slice(&d1.to_le_bytes());
        let hash = name64(&texture_name("tempesta"));
        data[e + 32..e + 40].copy_from_slice(&hash.to_le_bytes());
        data
    }

    #[test]
    fn decodes_a_vehicle_picture_from_a_store() {
        let store = bcpack::ttpf::Store::from_bytes(synthetic_store()).unwrap();
        let textures: HashMap<u64, bcpack::ttpf::Texture> = store
            .textures()
            .unwrap()
            .into_iter()
            .map(|t| (t.hash, t))
            .collect();
        let window = bcpack::bc1::Window::default_table();
        let quads = bcpack::bc1::QuadTable::default_table();
        let mut decoder = bcpack::TextureDecoder::new(&store, &window, &quads);
        let pic = decode_picture(&mut decoder, &textures, "tempesta")
            .unwrap()
            .expect("tempesta picture");
        assert_eq!((pic.width, pic.height), (256, 128));
        assert_eq!(pic.rgba.len(), 256 * 128 * 4);
        // A model with no picture in the store is a clean miss.
        assert!(
            decode_picture(&mut decoder, &textures, "thrax")
                .unwrap()
                .is_none()
        );
    }
}
