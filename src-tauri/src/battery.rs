use std::process::Command;
use serde::Serialize;

#[derive(Serialize, PartialEq, Clone, Copy, Debug)]
pub enum HealthState {
    Good,
    Maintenance,
    Critical,
}

#[derive(Serialize, Debug)]
pub struct BatteryInfo {
    pub style: String,      
    pub health: HealthState,
    pub capacity_percent: u8, 
}

pub fn get_battery_info() -> BatteryInfo {
    // We run a combined PowerShell script to fetch data from TWO different WMI classes
    // 1. BatteryStaticData (For Design Capacity & Chemistry)
    // 2. BatteryFullChargedCapacity (For Actual Max Capacity)
    let ps_script = r#"
        $static = Get-WmiObject -Class BatteryStaticData -Namespace root/wmi | Select-Object -First 1;
        $dynamic = Get-WmiObject -Class BatteryFullChargedCapacity -Namespace root/wmi | Select-Object -First 1;
        Write-Output "DesignedCapacity:$($static.DesignedCapacity)";
        Write-Output "Chemistry:$($static.Chemistry)";
        Write-Output "FullChargedCapacity:$($dynamic.FullChargedCapacity)";
    "#;

    let output = Command::new("powershell")
        .args(["/C", ps_script])
        .output();

    let mut designed_cap: f32 = 0.0;
    let mut current_cap: f32 = 0.0;
    let mut style = "flat".to_string(); 

    if let Ok(o) = output {
        let stdout = String::from_utf8_lossy(&o.stdout);
        
        for line in stdout.lines() {
            let parts: Vec<&str> = line.split(':').collect();
            if parts.len() < 2 { continue; } 

            let key = parts[0].trim();
            let value = parts[1].trim();

            match key {
                "DesignedCapacity" => {
                    if let Ok(val) = value.parse::<f32>() { designed_cap = val; }
                },
                "FullChargedCapacity" => {
                    if let Ok(val) = value.parse::<f32>() { current_cap = val; }
                },
                "Chemistry" => {
                    if value.contains("LION") || value.contains("Li-Ion") {
                        style = "stick".to_string();
                    }
                },
                _ => {}
            }
        }
    }

    // --- HEALTH LOGIC ---
    let health_state = if designed_cap > 0.0 && current_cap > 0.0 {
        let health_percent = (current_cap / designed_cap) * 100.0;
        
        println!("BATTERY DEBUG: Design: {:.0} | Current: {:.0} | Health: {:.2}%", 
            designed_cap, current_cap, health_percent);
        
        if health_percent < 40.0 {
            HealthState::Critical 
        } else if health_percent < 70.0 {
            HealthState::Maintenance 
        } else {
            HealthState::Good
        }
    } else {
        // If we still get 0, it likely means we are on a Desktop without a battery
        // Or the driver failed to report. We default to Good to avoid red flashing.
        println!("BATTERY DEBUG: No battery data found (Design: {}, Current: {})", designed_cap, current_cap);
        HealthState::Good 
    };

    let percent = if designed_cap > 0.0 { ((current_cap / designed_cap) * 100.0) as u8 } else { 100 };

    BatteryInfo {
        style,
        health: health_state,
        capacity_percent: percent,
    }
}