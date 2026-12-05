include!(concat!(env!("OUT_DIR"), "/asm_blobs.rs"));
use pymem::{Pymem, protection, allocation};
use std::mem::size_of as sizeof;

pub const LIGHTING_AMBIENT: usize = 0x86CFA98;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Vector3(pub f32, pub f32, pub f32);

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct shared_memory {
    pub enabled: bool,
    pub set: usize,
    pub get: usize,
    pub spoof: usize,
    pub why: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pm: Pymem = Pymem::open_process_from_name("RobloxPlayerBeta.exe")?;
   
    let base: usize = pm.base_address()?;
    println!("base: {:#X}", base);

    let shlwapi = pm.module("shlwapi.dll")?; // the goat
    println!("shlwapi: {:#X}", shlwapi.base);

    let descriptor: usize = pm.read_ptr(base + LIGHTING_AMBIENT)?;
    println!("descriptor: {:#X}", descriptor);

    let get: usize = pm.read_ptr(descriptor + 0x8)?; 
    println!("get: {:#X}", get);

    let set: usize = pm.read_ptr(descriptor + 0x10)?;
    println!("set: {:#X}", set);

    let spoof = Vector3(0.27451, 0.27451, 0.27451);
    let spoof_bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&spoof as *const Vector3 as *const u8, sizeof::<Vector3>()) };
    let spoof_addr = pm.allocate_ex(spoof_bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(spoof_addr, spoof_bytes)?;

    let why = Vector3(1.0, 1.0, 1.0);
    let why_bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&why as *const Vector3 as *const u8, sizeof::<Vector3>()) };
    let why_addr = pm.allocate_ex(why_bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(why_addr, why_bytes)?;

    let sm: shared_memory = shared_memory {
        enabled: true,
        set: set,
        get: get,
        spoof: spoof_addr,
        why: why_addr,
    };

    let bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&sm as *const shared_memory as *const u8, std::mem::size_of::<shared_memory>()) };
    let sm_addr = pm.allocate_ex(bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(sm_addr, bytes)?;

    println!("shared memory: {:#X}", sm_addr);

    let mut get_asm: Vec<u8> = ASM_GET.to_vec();
    if let Some(pos) = get_asm.windows(8).position(|w: &[u8]| w == 0x1151721933u64.to_le_bytes()) {
        get_asm[pos..pos + 8].copy_from_slice(&(sm_addr as u64).to_le_bytes());
    }

    let mut set_asm: Vec<u8> = ASM_SET.to_vec();
    if let Some(pos) = set_asm.windows(8).position(|w: &[u8]| w == 0x1151721933u64.to_le_bytes()) {
        set_asm[pos..pos + 8].copy_from_slice(&(sm_addr as u64).to_le_bytes());
    }

    let get_addr = shlwapi.base + 0x1000;
    println!("get hook: {:#X}", get_addr);

    let set_addr = get_addr + get_asm.len();
    println!("set hook: {:#X}", set_addr);

    pm.suspend_thread(pm.main_thread_id()?)?;

    pm.with_protection(get_addr, get_asm.len(), protection::PAGE_EXECUTE_READWRITE, |_| {
        return pm.write_bytes(get_addr, &get_asm);
    })?;
    
    pm.with_protection(set_addr, set_asm.len(), protection::PAGE_EXECUTE_READWRITE, |_| {
        return pm.write_bytes(set_addr, &set_asm);
    })?;
    
    pm.resume_thread(pm.main_thread_id()?)?;

    pm.write_ptr(descriptor + 0x8, get_addr)?;
    pm.write_ptr(descriptor + 0x10, set_addr)?;

    return Ok(());
}
