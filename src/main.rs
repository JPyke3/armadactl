use armada_lib::{
    ArmadaClient, Backend, FakeBackend,
    state::{CpuState, FanState, GpuState, SystemStatus},
};
use clap::{Args, Parser, Subcommand, ValueEnum};

// Clap
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Turn debugging information on
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand, Debug)]
enum Commands {
    Status {
        #[arg(long, short, value_enum, default_value_t = OutputTypes::Human)]
        output: OutputTypes,

        #[command(flatten)]
        selection: StatusSelection,
    },
    Set {
        #[command(subcommand)]
        setting: Setting,
    },
    Suspend,
    Resume,
}

#[derive(Debug, Clone, Subcommand)]
enum Setting {
    Profile { profile: ProfileArg },
}

#[derive(Debug, Clone, ValueEnum)]
enum ProfileArg {
    Eco,
    Balanced,
    Performance,
}

#[derive(Subcommand, Debug, Clone, Copy, ValueEnum)]
enum OutputTypes {
    Human,
    Plain,
}

#[derive(Debug, Args, Clone, Copy)]
struct StatusSelection {
    /// Show system stats
    #[arg(long)]
    system: bool,

    /// Show CPU stats
    #[arg(long)]
    cpu: bool,

    /// Show GPU stats
    #[arg(long)]
    gpu: bool,

    /// Show fan stats
    #[arg(long)]
    fan: bool,
}

impl StatusSelection {
    fn none_selected(&self) -> bool {
        !self.cpu && !self.gpu && !self.fan
    }

    fn show_system(&self) -> bool {
        self.system
    }

    fn show_cpu(&self) -> bool {
        self.cpu
    }

    fn show_gpu(&self) -> bool {
        self.gpu
    }

    fn show_fan(&self) -> bool {
        self.fan
    }
}

fn main() {
    let cli = Cli::parse();

    let backend = FakeBackend::new();

    // CLI Subcommands
    match &cli.command {
        Some(Commands::Status { output, selection }) => {
            let system_status = smol::block_on(poll_armada_status(backend));
            print_stats(&system_status, selection, output)
        }
        Some(Commands::Set { setting }) => {}
        Some(Commands::Suspend) => {}
        Some(Commands::Resume) => {}
        None => {}
    }
}

async fn poll_armada_status(backend: impl Backend) -> SystemStatus {
    let armada_client = ArmadaClient::with_backend(backend);
    match armada_client.status().await {
        Ok(status) => status,
        Err(err) => panic!("Error fetching Status: {err}"),
    }
}

fn print_stats(status: &SystemStatus, selection: &StatusSelection, output_type: &OutputTypes) {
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

fn print_all(status: &SystemStatus, output_type: &OutputTypes) {
    print_system(status, output_type);
    print_cpu(status.cpu(), output_type);
    print_gpu(status.gpu(), output_type);
    print_fan(status.fan(), output_type);
}

fn print_system(status: &SystemStatus, output_type: &OutputTypes) {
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
