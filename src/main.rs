mod cli;

use armada_lib::{
    ArmadaClient, ArmadaErr,
    backend::{CompositeBackend, PowerBackend},
    fake_backend::{FakeLightingBackend, FakePowerBackend},
    state::{CpuState, FanState, GpuState, PowerProfile, PowerStatus},
};
use clap::Parser;
use cli::{Cli, Commands, OutputTypes, StatusSelection};
use std::process::ExitCode;

use crate::cli::{ProfileArg, Setting};

fn main() -> ExitCode {
    match smol::block_on(run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("armadactl: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), ArmadaErr> {
    let cli = Cli::parse();

    let power_backend = FakePowerBackend::new(); //TODO: Change to real backend
    let lighting_backend = FakeLightingBackend::new();
    let backend = CompositeBackend::new(power_backend, lighting_backend);
    let armada_client = ArmadaClient::new(backend);

    // CLI Subcommands
    match cli.command() {
        Some(Commands::Status { output, selection }) => {
            let system_status = poll_armada_status(&armada_client).await?;
            Ok(print_stats(&system_status, selection, output))
        }
        Some(Commands::Set { setting }) => set_armada_setting(&armada_client, &setting).await,
        Some(Commands::Suspend) => suspend(&armada_client).await,
        Some(Commands::Resume) => resume(&armada_client).await,
        None => Ok(()),
    }
}

async fn resume<B: PowerBackend>(armada_client: &ArmadaClient<B>) -> Result<(), ArmadaErr> {
    armada_client.resume().await?;
    println!("System Resumed");
    Ok(())
}

async fn suspend<B: PowerBackend>(armada_client: &ArmadaClient<B>) -> Result<(), ArmadaErr> {
    armada_client.suspend().await?;
    println!("System Suspended");
    Ok(())
}

async fn set_armada_setting<B: PowerBackend>(
    armada_client: &ArmadaClient<B>,
    setting: &Setting,
) -> Result<(), ArmadaErr> {
    match setting {
        Setting::Profile { profile } => {
            let profile_arg = match profile {
                ProfileArg::Eco => PowerProfile::Eco,
                ProfileArg::Balanced => PowerProfile::Balanced,
                ProfileArg::Performance => PowerProfile::Performance,
            };
            armada_client.set_profile(profile_arg).await
        }
    }
}

async fn poll_armada_status<B: PowerBackend>(
    armada_client: &ArmadaClient<B>,
) -> Result<PowerStatus, ArmadaErr> {
    armada_client.power_state().await
}

fn print_stats(status: &PowerStatus, selection: &StatusSelection, output_type: &OutputTypes) {
    if selection.none_selected() {
        print_all(status, output_type);
    }

    if selection.show_system() {
        print_system(status, output_type);
    }

    if selection.show_cpu() {
        print_cpu(status.cpu(), output_type);
    }

    if selection.show_gpu() {
        print_gpu(status.gpu(), output_type);
    }

    if selection.show_fan() {
        print_fan(status.fan(), output_type);
    }
}

fn print_all(status: &PowerStatus, output_type: &OutputTypes) {
    print_system(status, output_type);
    print_cpu(status.cpu(), output_type);
    print_gpu(status.gpu(), output_type);
    print_fan(status.fan(), output_type);
}

fn print_system(status: &PowerStatus, output_type: &OutputTypes) {
    match output_type {
        OutputTypes::Human => {
            println!("System");
            println!("  {:<24} {}", "Power profile", status.power_profile());
            println!("  {:<24} {}°C", "Temperature", status.temperature());
            println!("  {:<24} {}", "Suspended", status.suspended());
            println!("")
        }
        OutputTypes::Plain => {
            println!("power_profile={}", status.power_profile());
            println!("temperature={}", status.temperature());
            println!("suspended={}", status.suspended());
        }
    }
}

fn print_cpu(cpu_state: &CpuState, output_type: &OutputTypes) {
    match output_type {
        OutputTypes::Human => {
            println!("Cpu");
            println!("  {:<24} {}", "Underclock", cpu_state.underclock());
            println!("");
            println!("Cpu Policies");
            println!("  {:<10} {:<12} {}", "POLICY", "CPUS", "MAX FREQUENCY");
            for policy in cpu_state.cpu_caps() {
                let numbers = policy
                    .related_cpus
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(", ");

                let policy_name = format!("policy{}", policy.id);

                println!(
                    "  {:<10} {:<12} {} KHz",
                    policy_name, numbers, policy.max_frequency_khz
                );
            }
            println!("");
        }
        OutputTypes::Plain => {
            println!("underclock={}", cpu_state.underclock());

            let policies = cpu_state
                .cpu_caps()
                .iter()
                .map(|policy| {
                    serde_json::json!({
                        "id": format!("policy{}", policy.id),
                        "related_cpus": &policy.related_cpus,
                        "max_frequency_khz": policy.max_frequency_khz,
                    })
                })
                .collect::<Vec<_>>();

            println!("cpu_policies={}", serde_json::Value::Array(policies));
        }
    }
}

fn print_gpu(gpu_state: &GpuState, output_type: &OutputTypes) {
    match output_type {
        OutputTypes::Human => {
            println!("Gpu");
            println!("  {:<24} {}", "Level", gpu_state.level());
            println!("  {:<24} {} MHz", "Auto Min", gpu_state.auto_min());
            println!("  {:<24} {} MHz", "Auto Max", gpu_state.auto_max());
            println!("  {:<24} {} MHz", "Manual Clock", gpu_state.manual_clock());
            println!(
                "  {:<24} {} MHz",
                "Manual Clock Min",
                gpu_state.manual_clock_min()
            );
            println!(
                "  {:<24} {} MHz",
                "Manual Clock Max",
                gpu_state.manual_clock_max()
            );
            println!("")
        }
        OutputTypes::Plain => {
            println!("gpu_level={}", gpu_state.level());
            println!("auto_min={}", gpu_state.auto_min());
            println!("auto_max={}", gpu_state.auto_max());
            println!("manual_clock={}", gpu_state.manual_clock());
            println!("manual_clock_min={}", gpu_state.manual_clock_min());
            println!("manual_clock_max={}", gpu_state.manual_clock_max());
        }
    }
}

fn print_fan(fan_state: &FanState, output_type: &OutputTypes) {
    match output_type {
        OutputTypes::Human => {
            println!("Fan");
            println!("  {:<24} {}", "Fan mode", fan_state.mode());
            println!("  {:<24} {}%", "PWM", fan_state.pwm_percent());
            println!("  {:<24} {} RPM", "Speed", fan_state.rpm());
            println!("")
        }
        OutputTypes::Plain => {
            println!("fan_mode={}", fan_state.mode());
            println!("pwm={}", fan_state.pwm());
            println!("rpm={}", fan_state.rpm());
        }
    };
}
