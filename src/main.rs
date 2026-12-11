include!(concat!(env!("OUT_DIR"), "/asm_blobs.rs"));
use pymem::{Pymem, protection, allocation};
use std::mem::size_of as sizeof;
use std::io::{self, Write};

mod offsets;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct Vector3(pub f32, pub f32, pub f32);

#[repr(C)]
#[derive(Debug, Clone, Copy, Default)]
pub struct shared_memory {
    pub enabled: bool,
    pub set: usize,
    pub get: usize, 
    pub real: usize,
    pub spoof: usize,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pm: Pymem = Pymem::open_process_from_name("RobloxPlayerBeta.exe")?;
   
    let base: usize = pm.base_address()?;
    println!("base: {:#X}", base);

    let shlwapi = pm.module("shlwapi.dll")?; // the goat
    println!("shlwapi: {:#X}", shlwapi.base);

    let descriptor: usize = pm.read_ptr(base + offsets::LIGHTING_AMBIENT)?;
    println!("descriptor: {:#X}", descriptor);

    let get: usize = pm.read_ptr(descriptor + 0x8)?; 
    println!("get: {:#X}", get);

    let set: usize = pm.read_ptr(descriptor + 0x10)?;
    println!("set: {:#X}", set);

    let real = Vector3(0.27451, 0.27451, 0.27451);
    let real_bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&real as *const Vector3 as *const u8, sizeof::<Vector3>()) };
    let real_addr = pm.allocate_ex(real_bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(real_addr, real_bytes)?;

    let spoof = Vector3(1.0, 0.0, 1.0);
    let spoof_bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&spoof as *const Vector3 as *const u8, sizeof::<Vector3>()) };
    let spoof_addr = pm.allocate_ex(spoof_bytes.len(), allocation::MEM_COMMIT | allocation::MEM_RESERVE, protection::PAGE_READWRITE)?;
    pm.write_bytes(spoof_addr, spoof_bytes)?;

    let sm: shared_memory = shared_memory {
        enabled: true,
        set: set,
        get: get,
        real: real_addr,
        spoof: spoof_addr,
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
        pm.write_bytes(set_addr, &set_asm)?;
        return pm.write_bytes(get_addr, &get_asm);
    })?;
    
    pm.resume_thread(pm.main_thread_id()?)?;

    pm.write_ptr(descriptor + 0x8, get_addr)?;
    pm.write_ptr(descriptor + 0x10, set_addr)?;

    println!("set color like 1, 1, 1 or exit to unhook (id say leave b4 you do this if teh game has a anti-cheat) and exit.\n----------------------------------------------------\n");

    let stdin = io::stdin();
    let mut input = String::new();
    loop {
        print!("Vector3: ");
        io::stdout().flush().unwrap();

        input.clear();
        if stdin.read_line(&mut input).unwrap() == 0 {
            break;
        }
        
        let trimmed = input.trim();
        if trimmed.eq_ignore_ascii_case("exit") {
            break;
        }

        let parts: Vec<&str> = trimmed.split(|c: char| c == ',' || c.is_whitespace()).filter(|s| !s.is_empty()).collect();
        if parts.len() != 3 {
            println!("exp 3 floats, got {}", parts.len());
            continue;
        }

        match (parts[0].parse::<f32>(), parts[1].parse::<f32>(), parts[2].parse::<f32>()) {
            (Ok(a), Ok(b), Ok(c)) => {
                let new = Vector3(a, b, c);
                let new_bytes: &[u8] = unsafe{ std::slice::from_raw_parts(&new as *const Vector3 as *const u8, sizeof::<Vector3>()) };
                pm.write_bytes(spoof_addr, new_bytes)?;
            }
            _ => {}
        }
    }

    pm.write_ptr(descriptor + 0x8, get)?;
    pm.write_ptr(descriptor + 0x10, set)?;
    return Ok(());
}