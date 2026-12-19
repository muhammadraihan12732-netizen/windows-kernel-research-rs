use wdm_model::{
    dispatch_buffered_ioctl, DeviceObject, DeviceSecurityPolicy, Irp, IrpStackLocation,
    MajorFunction, OpenHandleAccess, RequestorMode, FILE_DEVICE_RESEARCH, IOCTL_RESEARCH_ECHO,
    IOCTL_RESEARCH_GET_VERSION,
};

fn main() {
    let device = DeviceObject::new(
        "\\Device\\ResearchLab",
        FILE_DEVICE_RESEARCH,
        DeviceSecurityPolicy::default(),
    );

    println!("====================================");
    println!(" WINDOWS WDM RESEARCH SIMULATOR");
    println!("====================================");

    // ---------------------------------
    // Test 1: GET_VERSION
    // ---------------------------------

    println!();
    println!("[TEST 1] GET_VERSION");

    let mut version_irp = Irp::new(
        1001,
        RequestorMode::User,
        IrpStackLocation::device_control(IOCTL_RESEARCH_GET_VERSION, 0, 8),
    );

    let mut version_output = Vec::new();

    let result = dispatch_buffered_ioctl(
        &device,
        &mut version_irp,
        OpenHandleAccess::read_only(),
        &[],
        8,
        &mut version_output,
    );

    match result {
        Ok(()) => {
            println!("IRP ID      : {}", version_irp.id);
            println!("IRP Status  : {:?}", version_irp.state());
            println!("I/O Status  : {:?}", version_irp.io_status.status);
            println!("Bytes       : {}", version_irp.io_status.information);
            println!("Response    : {:02X?}", version_output);
        }

        Err(error) => {
            println!("IRP error: {error}");
        }
    }

    // ---------------------------------
    // Test 2: ECHO
    // ---------------------------------

    println!();
    println!("[TEST 2] ECHO");

    let message = b"Windows Kernel Research Lab";

    let mut echo_irp = Irp::new(
        1002,
        RequestorMode::User,
        IrpStackLocation::new(
            MajorFunction::DeviceControl,
            0,
            Some(IOCTL_RESEARCH_ECHO),
            message.len(),
            message.len(),
        ),
    );

    let mut echo_output = Vec::new();

    let result = dispatch_buffered_ioctl(
        &device,
        &mut echo_irp,
        OpenHandleAccess::read_write(),
        message,
        message.len(),
        &mut echo_output,
    );

    match result {
        Ok(()) => {
            println!("IRP ID      : {}", echo_irp.id);
            println!("IRP Status  : {:?}", echo_irp.state());
            println!("I/O Status  : {:?}", echo_irp.io_status.status);
            println!("Input       : {}", String::from_utf8_lossy(message));
            println!("Output      : {}", String::from_utf8_lossy(&echo_output));
        }

        Err(error) => {
            println!("IRP error: {error}");
        }
    }

    println!();
    println!("====================================");
    println!(" SIMULATION FINISHED");
    println!("====================================");
}
