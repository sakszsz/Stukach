use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::SystemTime;

use embed_manifest::manifest::{ActiveCodePage, DpiAwareness, Setting};
use embed_manifest::new_manifest;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=Cargo.toml");
    println!("cargo:rerun-if-changed=icon.ico");

    if env::var_os("CARGO_CFG_WINDOWS").is_none() {
        return;
    }

    let manifest_xml = new_manifest("Stukach")
        .dpi_awareness(DpiAwareness::PerMonitorV2)
        .active_code_page(ActiveCodePage::Utf8)
        .heap_type(embed_manifest::manifest::HeapType::SegmentHeap)
        .long_path_aware(Setting::Enabled)
        .to_string();

    let ico_bytes = fs::read("icon.ico").expect("failed to read icon.ico");
    let ver_bytes = build_version_info();
    let obj_bytes = build_windows_resource_coff(&ico_bytes, &ver_bytes, manifest_xml.as_bytes());

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("missing OUT_DIR"));
    fs::create_dir_all(&out_dir).expect("create OUT_DIR");
    let obj_path = out_dir.join("app-resources.obj");
    fs::write(&obj_path, obj_bytes).expect("write app-resources.obj");

    println!("cargo:rustc-link-arg-bins={}", obj_path.display());
}

fn push_utf16_nul(buf: &mut Vec<u8>, s: &str) {
    for unit in s.encode_utf16().chain(std::iter::once(0)) {
        buf.extend_from_slice(&unit.to_le_bytes());
    }
}

fn align4(buf: &mut Vec<u8>) {
    while !buf.len().is_multiple_of(4) {
        buf.push(0);
    }
}

fn write_ver_node(
    buf: &mut Vec<u8>,
    key: &str,
    w_value_len: u16,
    w_type: u16,
    write_body: impl FnOnce(&mut Vec<u8>),
) {
    let start = buf.len();
    buf.extend_from_slice(&0u16.to_le_bytes()); // wLength placeholder
    buf.extend_from_slice(&w_value_len.to_le_bytes());
    buf.extend_from_slice(&w_type.to_le_bytes());
    push_utf16_nul(buf, key);
    align4(buf);
    write_body(buf);
    let len = (buf.len() - start) as u16;
    buf[start..start + 2].copy_from_slice(&len.to_le_bytes());
}

fn build_version_info() -> Vec<u8> {
    let major: u16 = env::var("CARGO_PKG_VERSION_MAJOR")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let minor: u16 = env::var("CARGO_PKG_VERSION_MINOR")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let patch: u16 = env::var("CARGO_PKG_VERSION_PATCH")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let ver_str = format!("{major}.{minor}.{patch}.0");
    let desc = env::var("CARGO_PKG_DESCRIPTION")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Stukach — Windows auto-clicker & macro tool".to_string());
    let license = env::var("CARGO_PKG_LICENSE")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "GPL-2.0-only".to_string());

    let ver_ms = ((major as u32) << 16) | (minor as u32);
    let ver_ls = (patch as u32) << 16;

    let mut out = Vec::with_capacity(1024);
    write_ver_node(&mut out, "VS_VERSION_INFO", 52, 0, |buf| {
        // VS_FIXEDFILEINFO (52 bytes)
        buf.extend_from_slice(&0xFEEF_04BDu32.to_le_bytes()); // dwSignature
        buf.extend_from_slice(&0x0001_0000u32.to_le_bytes()); // dwStrucVersion
        buf.extend_from_slice(&ver_ms.to_le_bytes()); // dwFileVersionMS
        buf.extend_from_slice(&ver_ls.to_le_bytes()); // dwFileVersionLS
        buf.extend_from_slice(&ver_ms.to_le_bytes()); // dwProductVersionMS
        buf.extend_from_slice(&ver_ls.to_le_bytes()); // dwProductVersionLS
        buf.extend_from_slice(&0x3Fu32.to_le_bytes()); // dwFileFlagsMask
        buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileFlags
        buf.extend_from_slice(&0x0004_0004u32.to_le_bytes()); // dwFileOS = VOS_NT_WINDOWS32
        buf.extend_from_slice(&0x0000_0001u32.to_le_bytes()); // dwFileType = VFT_APP
        buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileSubtype
        buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateMS
        buf.extend_from_slice(&0u32.to_le_bytes()); // dwFileDateLS
        align4(buf);

        // StringFileInfo
        write_ver_node(buf, "StringFileInfo", 0, 1, |sf| {
            // 0409 = English (US), 04b0 = 1200 (Unicode UTF-16LE)
            write_ver_node(sf, "040904b0", 0, 1, |st| {
                let entries = [
                    ("FileDescription", desc.as_str()),
                    ("FileVersion", ver_str.as_str()),
                    ("InternalName", "Stukach"),
                    ("LegalCopyright", license.as_str()),
                    ("OriginalFilename", "Stukach.exe"),
                    ("ProductName", "Stukach"),
                    ("ProductVersion", ver_str.as_str()),
                ];
                for (idx, (k, v)) in entries.iter().enumerate() {
                    if idx > 0 {
                        align4(st);
                    }
                    let val_words = (v.encode_utf16().count() + 1) as u16;
                    write_ver_node(st, k, val_words, 1, |entry| {
                        push_utf16_nul(entry, v);
                    });
                }
            });
        });

        align4(buf);

        // VarFileInfo
        write_ver_node(buf, "VarFileInfo", 0, 1, |vf| {
            write_ver_node(vf, "Translation", 4, 0, |var| {
                // LANGID 0x0409 (en-US), CodePage 0x04B0 (1200 Unicode)
                var.extend_from_slice(&0x0409u16.to_le_bytes());
                var.extend_from_slice(&0x04B0u16.to_le_bytes());
            });
        });
    });

    out
}

fn parse_ico_frames(ico: &[u8]) -> Vec<(&[u8], &[u8])> {
    assert!(ico.len() >= 6, "icon.ico too small");
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let ico_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    assert!(reserved == 0 && ico_type == 1 && count > 0, "invalid icon.ico header");

    let mut frames = Vec::with_capacity(count);
    for i in 0..count {
        let off = 6 + i * 16;
        assert!(off + 16 <= ico.len(), "truncated ICONDIRENTRY");
        let size =
            u32::from_le_bytes([ico[off + 8], ico[off + 9], ico[off + 10], ico[off + 11]]) as usize;
        let data_off =
            u32::from_le_bytes([ico[off + 12], ico[off + 13], ico[off + 14], ico[off + 15]])
                as usize;
        assert!(
            size > 0 && data_off.saturating_add(size) <= ico.len(),
            "invalid icon frame bounds"
        );
        frames.push((&ico[off..off + 12], &ico[data_off..data_off + size]));
    }
    frames
}

fn build_group_icon_data(frames: &[(&[u8], &[u8])]) -> Vec<u8> {
    let mut out = Vec::with_capacity(6 + frames.len() * 14);
    out.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    out.extend_from_slice(&1u16.to_le_bytes()); // idType = 1 (icon)
    out.extend_from_slice(&(frames.len() as u16).to_le_bytes());
    for (idx, (dir12, _)) in frames.iter().enumerate() {
        out.extend_from_slice(dir12);
        out.extend_from_slice(&((idx + 1) as u16).to_le_bytes());
    }
    out
}

fn target_machine_and_reloc() -> (u16, u16) {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_else(|_| "x86_64".to_string());
    match arch.as_str() {
        "x86" => (0x014c, 7),      // IMAGE_FILE_MACHINE_I386, IMAGE_REL_I386_DIR32NB
        "aarch64" => (0xaa64, 2),  // IMAGE_FILE_MACHINE_ARM64, IMAGE_REL_ARM64_ADDR32NB
        _ => (0x8664, 3),          // IMAGE_FILE_MACHINE_AMD64, IMAGE_REL_AMD64_ADDR32NB
    }
}

fn push_dir_table(buf: &mut Vec<u8>, id_count: u16) {
    let mut t = [0u8; 16];
    t[14..16].copy_from_slice(&id_count.to_le_bytes());
    buf.extend_from_slice(&t);
}

fn push_dir_entry(buf: &mut Vec<u8>, id: u32, offset: u32, is_subdir: bool) {
    buf.extend_from_slice(&id.to_le_bytes());
    let val = (offset & 0x7FFF_FFFF) | if is_subdir { 0x8000_0000 } else { 0 };
    buf.extend_from_slice(&val.to_le_bytes());
}

fn build_windows_resource_coff(ico_bytes: &[u8], ver_bytes: &[u8], manifest_xml: &[u8]) -> Vec<u8> {
    let frames = parse_ico_frames(ico_bytes);
    let grp_icon = build_group_icon_data(&frames);

    // Leaf items sorted strictly by resource Type ID:
    // 3 (RT_ICON), 14 (RT_GROUP_ICON), 16 (RT_VERSION), 24 (RT_MANIFEST)
    let mut blobs: Vec<&[u8]> = Vec::with_capacity(frames.len() + 3);
    for (_, data) in &frames {
        blobs.push(data);
    }
    blobs.push(&grp_icon);
    blobs.push(ver_bytes);
    blobs.push(manifest_xml);

    let icon_count = frames.len();
    let total_leaves = blobs.len();

    let root_off = 0u32;
    let type3_dir_off = root_off + 16 + 4 * 8;
    let type14_dir_off = type3_dir_off + 16 + (icon_count as u32) * 8;
    let type16_dir_off = type14_dir_off + 16 + 8;
    let type24_dir_off = type16_dir_off + 16 + 8;
    let lang_dirs_base = type24_dir_off + 16 + 8;
    let data_entries_base = lang_dirs_base + (total_leaves as u32) * 24;
    let header_end = data_entries_base + (total_leaves as u32) * 16;

    let mut rsrc = Vec::with_capacity(
        header_end as usize + ico_bytes.len() + ver_bytes.len() + manifest_xml.len() + 256,
    );

    // Level 1: Root Directory (Types 3, 14, 16, 24)
    push_dir_table(&mut rsrc, 4);
    push_dir_entry(&mut rsrc, 3, type3_dir_off, true);
    push_dir_entry(&mut rsrc, 14, type14_dir_off, true);
    push_dir_entry(&mut rsrc, 16, type16_dir_off, true);
    push_dir_entry(&mut rsrc, 24, type24_dir_off, true);

    // Level 2: Name/ID Directories
    push_dir_table(&mut rsrc, icon_count as u16);
    for i in 0..icon_count {
        push_dir_entry(&mut rsrc, (i + 1) as u32, lang_dirs_base + (i as u32) * 24, true);
    }
    push_dir_table(&mut rsrc, 1);
    push_dir_entry(&mut rsrc, 1, lang_dirs_base + (icon_count as u32) * 24, true);
    push_dir_table(&mut rsrc, 1);
    push_dir_entry(
        &mut rsrc,
        1,
        lang_dirs_base + ((icon_count + 1) as u32) * 24,
        true,
    );
    push_dir_table(&mut rsrc, 1);
    push_dir_entry(
        &mut rsrc,
        1,
        lang_dirs_base + ((icon_count + 2) as u32) * 24,
        true,
    );

    // Level 3: Language Directories (1033 = en-US)
    for i in 0..total_leaves {
        push_dir_table(&mut rsrc, 1);
        push_dir_entry(&mut rsrc, 1033, data_entries_base + (i as u32) * 16, false);
    }

    assert_eq!(rsrc.len() as u32, data_entries_base);
    rsrc.resize(header_end as usize, 0);

    let mut relocs = Vec::with_capacity(total_leaves);
    for (i, blob) in blobs.iter().enumerate() {
        while rsrc.len() % 8 != 0 {
            rsrc.push(0);
        }
        let data_off = rsrc.len() as u32;
        rsrc.extend_from_slice(blob);

        let entry_off = (data_entries_base as usize) + i * 16;
        rsrc[entry_off..entry_off + 4].copy_from_slice(&data_off.to_le_bytes());
        rsrc[entry_off + 4..entry_off + 8].copy_from_slice(&(blob.len() as u32).to_le_bytes());
        relocs.push(entry_off as u32);
    }
    while rsrc.len() % 8 != 0 {
        rsrc.push(0);
    }

    let (machine, reloc_type) = target_machine_and_reloc();
    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as u32);
    let raw_size = rsrc.len() as u32;
    let raw_ptr = 60u32;
    let reloc_ptr = raw_ptr + raw_size;
    let num_relocs = relocs.len() as u16;
    let symtab_ptr = reloc_ptr + (relocs.len() as u32) * 10;

    let mut coff = Vec::with_capacity(symtab_ptr as usize + 40);
    coff.extend_from_slice(&machine.to_le_bytes());
    coff.extend_from_slice(&1u16.to_le_bytes());
    coff.extend_from_slice(&timestamp.to_le_bytes());
    coff.extend_from_slice(&symtab_ptr.to_le_bytes());
    coff.extend_from_slice(&2u32.to_le_bytes());
    coff.extend_from_slice(&0u16.to_le_bytes());
    coff.extend_from_slice(&0u16.to_le_bytes());

    coff.extend_from_slice(b".rsrc\0\0\0");
    coff.extend_from_slice(&0u32.to_le_bytes());
    coff.extend_from_slice(&0u32.to_le_bytes());
    coff.extend_from_slice(&raw_size.to_le_bytes());
    coff.extend_from_slice(&raw_ptr.to_le_bytes());
    coff.extend_from_slice(&reloc_ptr.to_le_bytes());
    coff.extend_from_slice(&0u32.to_le_bytes());
    coff.extend_from_slice(&num_relocs.to_le_bytes());
    coff.extend_from_slice(&0u16.to_le_bytes());
    coff.extend_from_slice(&[0x40, 0x00, 0x30, 0xC0]);

    coff.extend_from_slice(&rsrc);

    for addr in relocs {
        coff.extend_from_slice(&addr.to_le_bytes());
        coff.extend_from_slice(&0u32.to_le_bytes());
        coff.extend_from_slice(&reloc_type.to_le_bytes());
    }

    coff.extend_from_slice(b".rsrc\0\0\0");
    coff.extend_from_slice(&0u32.to_le_bytes());
    coff.extend_from_slice(&1u16.to_le_bytes());
    coff.extend_from_slice(&[0, 0, 3, 1]);
    coff.extend_from_slice(&raw_size.to_le_bytes());
    coff.extend_from_slice(&num_relocs.to_le_bytes());
    coff.extend_from_slice(&[0u8; 12]);
    coff.extend_from_slice(&[0u8; 4]);

    coff
}
