use std::process::Command;
use serde::Serialize;

// The structure that will be sent to our Svelte frontend
#[derive(Serialize)]
pub struct SystemInfo {
    pub manufacturer: String,
    pub model: String,
}

#[tauri::command]
fn get_battery_level() -> String {
    let output = Command::new("powershell")
        .args([
            "/C",
            "Get-CimInstance -ClassName Win32_Battery -ErrorAction SilentlyContinue | Select-Object -ExpandProperty EstimatedChargeRemaining"
        ])
        .output();

    if let Ok(o) = output {
        let level_str = String::from_utf8_lossy(&o.stdout).trim().to_string();
        if !level_str.is_empty() {
            return level_str;
        }
    }
    "No battery".to_string()
}

// OUR NEW HARDWARE DETECTION ENGINE
#[tauri::command]
fn get_system_info() -> SystemInfo {
    // 1. Get Manufacturer (e.g., "HP", "LENOVO", "Dell Inc.")
    let manu_out = Command::new("powershell")
        .args(["/C", "Get-CimInstance Win32_ComputerSystem | Select-Object -ExpandProperty Manufacturer"])
        .output();
        
    let manufacturer = match manu_out {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        Err(_) => "Unknown".to_string(),
    };

    // 2. Get Model (e.g., "HP Pavilion", "ThinkPad T14")
    let model_out = Command::new("powershell")
        .args(["/C", "Get-CimInstance Win32_ComputerSystem | Select-Object -ExpandProperty Model"])
        .output();
        
    let model = match model_out {
        Ok(output) => String::from_utf8_lossy(&output.stdout).trim().to_string(),
        Err(_) => "Unknown".to_string(),
    };

    SystemInfo {
        manufacturer,
        model,
    }
}


// 1. Define the Capabilities Schema
#[derive(Serialize)]
pub struct Capabilities {
    pub supports_battery_limit: bool,
    pub limit_value: u8,
    pub supports_thermal: bool,
}





// THE EXECUTION ENGINE
// THE EXECUTION ENGINE
#[tauri::command]
fn toggle_battery_optimization(enable: bool) -> Result<String, String> {
    if enable {
        // 1. Limit CPU Maximum State to 60% on battery
        Command::new("powercfg")
            .args(["/setdcvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "60"])
            .output()
            .map_err(|e| e.to_string())?;

        // 2. Limit CPU Maximum State to 60% when plugged in (just in case you are testing on AC power)
        Command::new("powercfg")
            .args(["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "60"])
            .output()
            .map_err(|e| e.to_string())?;

        // 3. Apply the CPU changes to whatever plan you are currently using
        Command::new("powercfg")
            .args(["/setactive", "SCHEME_CURRENT"])
            .output()
            .map_err(|e| e.to_string())?;

        Ok("Optimized: CPU Limited to 60%".to_string())
    } else {
        // 1. Restore CPU Maximum State to 100% on battery
        Command::new("powercfg")
            .args(["/setdcvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"])
            .output()
            .map_err(|e| e.to_string())?;

        // 2. Restore CPU Maximum State to 100% on AC power
        Command::new("powercfg")
            .args(["/setacvalueindex", "SCHEME_CURRENT", "SUB_PROCESSOR", "PROCTHROTTLEMAX", "100"])
            .output()
            .map_err(|e| e.to_string())?;

        // 3. Apply the CPU changes
        Command::new("powercfg")
            .args(["/setactive", "SCHEME_CURRENT"])
            .output()
            .map_err(|e| e.to_string())?;

        Ok("Restored: CPU Restored to 100%".to_string())
    }
}




// 2. The Mock Engine
#[tauri::command]
fn get_capabilities(manufacturer: String) -> Capabilities {
    let brand = manufacturer.to_lowercase();

    if brand.contains("hp") {
        // HP detected: Enable battery limit and thermals
        Capabilities {
            supports_battery_limit: true,
            limit_value: 80,
            supports_thermal: true,
        }
    } else if brand.contains("lenovo") {
        // Lenovo detected: Maybe they support different limits
        Capabilities {
            supports_battery_limit: true,
            limit_value: 60,
            supports_thermal: false,
        }
    } else {
        // Generic/Unknown fallback: Disable proprietary features
        Capabilities {
            supports_battery_limit: false,
            limit_value: 100,
            supports_thermal: false,
        }
    }
}


#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        // FIX: Add get_capabilities to this list!
        .invoke_handler(tauri::generate_handler![
            get_battery_level, 
            get_system_info, 
            get_capabilities,
            toggle_battery_optimization
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}