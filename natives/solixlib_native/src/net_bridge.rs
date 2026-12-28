//! Cross-platform networking native bridge using std::net.

use crate::{
    lock_poison_safe, read_solix_bytes, read_solix_chars, register_symbol_variants,
    set_native_error, NativeCFunctionPtr, RegisterNativeCallback, SolixCValue,
};
use std::collections::HashMap;
use std::ffi::c_void;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

enum SocketHandle {
    TcpListener(TcpListener),
    TcpStream(TcpStream),
    UdpSocket(UdpSocket),
}

enum ListenerLookup {
    Ready(TcpListener),
    CloneFailed(std::io::Error),
    Invalid,
}

static NEXT_SOCKET_ID: LazyLock<Mutex<i64>> = LazyLock::new(|| Mutex::new(1));
static SOCKET_MAP: LazyLock<Mutex<HashMap<i64, SocketHandle>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn allocate_socket_id() -> i64 {
    let mut lock = lock_poison_safe(&NEXT_SOCKET_ID);
    let identifier = *lock;
    *lock += 1;
    identifier
}

fn insert_socket(handle: SocketHandle) -> i64 {
    let socket_id = allocate_socket_id();
    lock_poison_safe(&SOCKET_MAP).insert(socket_id, handle);
    socket_id
}

fn signal_net_error(vm_context: *mut c_void, out_error: *mut SolixCValue, detail: &str) {
    let error_message = format!("[E0333] Network operation failed on socket: {detail}");
    unsafe { set_native_error(vm_context, out_error, &error_message) };
}

fn apply_socket_timeout(
    vm_context: *mut c_void,
    socket_id: i64,
    timeout_millis: i32,
    is_read: bool,
    out_error: *mut SolixCValue,
) -> bool {
    let duration_opt = if timeout_millis <= 0 {
        None
    } else {
        Some(Duration::from_millis(timeout_millis as u64))
    };
    let map = lock_poison_safe(&SOCKET_MAP);
    let result = match map.get(&socket_id) {
        Some(SocketHandle::TcpStream(stream)) => {
            if is_read {
                stream.set_read_timeout(duration_opt)
            } else {
                stream.set_write_timeout(duration_opt)
            }
        }
        Some(SocketHandle::UdpSocket(socket)) => {
            if is_read {
                socket.set_read_timeout(duration_opt)
            } else {
                socket.set_write_timeout(duration_opt)
            }
        }
        _ => {
            let kind_label = if is_read { "read" } else { "write" };
            signal_net_error(
                vm_context,
                out_error,
                &format!("cannot set {kind_label} timeout on invalid socket ID {socket_id}"),
            );
            return false;
        }
    };
    match result {
        Ok(()) => true,
        Err(timeout_err) => {
            let kind_label = if is_read { "read" } else { "write" };
            signal_net_error(
                vm_context,
                out_error,
                &format!("set_{kind_label}_timeout failed: {timeout_err}"),
            );
            false
        }
    }
}

pub unsafe extern "C-unwind" fn tcp_listener_native_bind(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count == 0 || args.is_null() {
        return SolixCValue::from_i64(0);
    }
    let address = unsafe { (*args.add(0)).as_ref() };
    let host_port = unsafe { read_solix_chars(vm_context, address) };

    match TcpListener::bind(&host_port) {
        Ok(listener) => SolixCValue::from_i64(insert_socket(SocketHandle::TcpListener(listener))),
        Err(bind_error) => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("bind to '{host_port}' failed: {bind_error}"),
            );
            SolixCValue::from_i64(0)
        }
    }
}

unsafe fn run_blocking_or_inline<Output, WorkFn>(
    vm_context: *mut c_void,
    work: WorkFn,
) -> Option<Output>
where
    WorkFn: FnOnce() -> Output + Send + 'static,
    Output: Send + 'static,
{
    if let Some(context_ref) = unsafe { crate::validate_vm_context(vm_context) } {
        unsafe { context_ref.run_blocking(work) }
    } else {
        Some(work())
    }
}

pub unsafe extern "C-unwind" fn tcp_listener_native_accept(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count == 0 || args.is_null() {
        return SolixCValue::from_i64(0);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };

    let lookup_result = {
        let map = lock_poison_safe(&SOCKET_MAP);
        match map.get(&socket_id) {
            Some(SocketHandle::TcpListener(listener)) => match listener.try_clone() {
                Ok(cloned) => ListenerLookup::Ready(cloned),
                Err(clone_error) => ListenerLookup::CloneFailed(clone_error),
            },
            _ => ListenerLookup::Invalid,
        }
    };

    match lookup_result {
        ListenerLookup::Ready(listener) => {
            let accept_outcome = unsafe { run_blocking_or_inline(vm_context, move || listener.accept()) };
            match accept_outcome {
                Some(Ok((stream, _peer_addr))) => {
                    SolixCValue::from_i64(insert_socket(SocketHandle::TcpStream(stream)))
                }
                Some(Err(accept_error)) => {
                    signal_net_error(
                        vm_context,
                        out_error,
                        &format!("accept failed: {accept_error}"),
                    );
                    SolixCValue::from_i64(0)
                }
                None => {
                    signal_net_error(vm_context, out_error, "accept failed: worker panicked");
                    SolixCValue::from_i64(0)
                }
            }
        }
        ListenerLookup::CloneFailed(clone_error) => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("failed to clone listener socket ID {socket_id}: {clone_error}"),
            );
            SolixCValue::from_i64(0)
        }
        ListenerLookup::Invalid => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("invalid or closed listener socket ID {socket_id}"),
            );
            SolixCValue::from_i64(0)
        }
    }
}

pub unsafe extern "C-unwind" fn tcp_stream_native_connect(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count == 0 || args.is_null() {
        return SolixCValue::from_i64(0);
    }
    let address = unsafe { (*args.add(0)).as_ref() };
    let host_port = unsafe { read_solix_chars(vm_context, address) };
    let host_port_worker = host_port.clone();
    let connect_outcome =
        unsafe { run_blocking_or_inline(vm_context, move || TcpStream::connect(&host_port_worker)) };

    match connect_outcome {
        Some(Ok(stream)) => SolixCValue::from_i64(insert_socket(SocketHandle::TcpStream(stream))),
        Some(Err(connect_error)) => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("connect to '{host_port}' failed: {connect_error}"),
            );
            SolixCValue::from_i64(0)
        }
        None => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("connect to '{host_port}' failed: worker panicked"),
            );
            SolixCValue::from_i64(0)
        }
    }
}

pub unsafe extern "C-unwind" fn tcp_stream_native_connect_timeout(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::from_i64(0);
    }
    let address = unsafe { (*args.add(0)).as_ref() };
    let timeout_millis = unsafe { (*args.add(1)).as_i32() };
    let host_port = unsafe { read_solix_chars(vm_context, address) };

    if timeout_millis <= 0 {
        let host_port_worker = host_port.clone();
        let connect_outcome = unsafe {
            run_blocking_or_inline(vm_context, move || TcpStream::connect(&host_port_worker))
        };
        match connect_outcome {
            Some(Ok(stream)) => {
                return SolixCValue::from_i64(insert_socket(SocketHandle::TcpStream(stream)));
            }
            Some(Err(connect_error)) => {
                signal_net_error(
                    vm_context,
                    out_error,
                    &format!("connect to '{host_port}' failed: {connect_error}"),
                );
                return SolixCValue::from_i64(0);
            }
            None => {
                signal_net_error(
                    vm_context,
                    out_error,
                    &format!("connect to '{host_port}' failed: worker panicked"),
                );
                return SolixCValue::from_i64(0);
            }
        }
    }

    let timeout_duration = Duration::from_millis(timeout_millis as u64);
    let host_port_worker = host_port.clone();
    let connect_outcome = unsafe {
        run_blocking_or_inline(vm_context, move || -> Result<TcpStream, String> {
            let resolved_addrs = host_port_worker
                .to_socket_addrs()
                .map_err(|resolve_error| {
                    format!("failed to resolve '{host_port_worker}': {resolve_error}")
                })?;
            let mut last_error: Option<std::io::Error> = None;
            for resolved_addr in resolved_addrs {
                match TcpStream::connect_timeout(&resolved_addr, timeout_duration) {
                    Ok(stream) => return Ok(stream),
                    Err(connect_error) => last_error = Some(connect_error),
                }
            }
            let reason = last_error.map_or_else(
                || format!("no socket addresses resolved for '{host_port_worker}'"),
                |err| {
                    format!(
                        "connect_timeout to '{host_port_worker}' ({timeout_millis} ms) failed: {err}"
                    )
                },
            );
            Err(reason)
        })
    };
    match connect_outcome {
        Some(Ok(stream)) => SolixCValue::from_i64(insert_socket(SocketHandle::TcpStream(stream))),
        Some(Err(reason)) => {
            signal_net_error(vm_context, out_error, &reason);
            SolixCValue::from_i64(0)
        }
        None => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("connect_timeout to '{host_port}' failed: worker panicked"),
            );
            SolixCValue::from_i64(0)
        }
    }
}

pub unsafe extern "C-unwind" fn socket_native_set_read_timeout(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::from_bool(false);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let timeout_millis = unsafe { (*args.add(1)).as_i32() };
    SolixCValue::from_bool(apply_socket_timeout(
        vm_context,
        socket_id,
        timeout_millis,
        true,
        out_error,
    ))
}

pub unsafe extern "C-unwind" fn socket_native_set_write_timeout(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::from_bool(false);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let timeout_millis = unsafe { (*args.add(1)).as_i32() };
    SolixCValue::from_bool(apply_socket_timeout(
        vm_context,
        socket_id,
        timeout_millis,
        false,
        out_error,
    ))
}

pub unsafe extern "C-unwind" fn tcp_stream_native_write(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::from_i32(0);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let buffer_address = unsafe { (*args.add(1)).as_ref() };
    let write_bytes = unsafe { read_solix_bytes(vm_context, buffer_address) };

    let cloned_stream = {
        let map = lock_poison_safe(&SOCKET_MAP);
        match map.get(&socket_id) {
            Some(SocketHandle::TcpStream(stream)) => stream.try_clone().ok(),
            _ => None,
        }
    };
    if let Some(mut stream) = cloned_stream {
        match stream.write(&write_bytes) {
            Ok(bytes_written) => SolixCValue::from_i32(bytes_written as i32),
            Err(write_error) => {
                signal_net_error(
                    vm_context,
                    out_error,
                    &format!("write failed: {write_error}"),
                );
                SolixCValue::from_i32(-1)
            }
        }
    } else {
        signal_net_error(
            vm_context,
            out_error,
            &format!("invalid or closed stream socket ID {socket_id}"),
        );
        SolixCValue::from_i32(-1)
    }
}

pub unsafe extern "C-unwind" fn tcp_stream_native_read(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::null();
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let max_bytes = (unsafe { (*args.add(1)).as_i32() }.max(1) as usize).min(16 * 1024 * 1024);

    let cloned_stream = {
        let map = lock_poison_safe(&SOCKET_MAP);
        match map.get(&socket_id) {
            Some(SocketHandle::TcpStream(stream)) => stream.try_clone().ok(),
            _ => None,
        }
    };
    if let Some(mut stream) = cloned_stream {
        let read_outcome = unsafe {
            run_blocking_or_inline(vm_context, move || {
                let mut buffer = vec![0u8; max_bytes];
                stream.read(&mut buffer).map(|bytes_read| {
                    buffer.truncate(bytes_read);
                    buffer
                })
            })
        };
        match read_outcome {
            Some(Ok(buffer)) => {
                let allocated_address = unsafe { crate::alloc_solix_bytes(vm_context, &buffer) };
                SolixCValue::from_ref(allocated_address)
            }
            Some(Err(read_error)) => {
                signal_net_error(vm_context, out_error, &format!("read failed: {read_error}"));
                SolixCValue::null()
            }
            None => {
                signal_net_error(vm_context, out_error, "read failed: worker panicked");
                SolixCValue::null()
            }
        }
    } else {
        signal_net_error(
            vm_context,
            out_error,
            &format!("invalid or closed stream socket ID {socket_id}"),
        );
        SolixCValue::null()
    }
}

pub unsafe extern "C-unwind" fn socket_native_close(
    _vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    _out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count == 0 || args.is_null() {
        return SolixCValue::from_bool(false);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let removed_handle = lock_poison_safe(&SOCKET_MAP).remove(&socket_id);
    if let Some(SocketHandle::TcpStream(stream)) = &removed_handle {
        // Wake any threads blocked inside cloned TcpStream::read() calls immediately.
        let _ = stream.shutdown(std::net::Shutdown::Both);
    }
    SolixCValue::from_bool(removed_handle.is_some())
}

pub unsafe extern "C-unwind" fn udp_socket_native_bind(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count == 0 || args.is_null() {
        return SolixCValue::from_i64(0);
    }
    let address = unsafe { (*args.add(0)).as_ref() };
    let host_port = unsafe { read_solix_chars(vm_context, address) };

    match UdpSocket::bind(&host_port) {
        Ok(socket) => SolixCValue::from_i64(insert_socket(SocketHandle::UdpSocket(socket))),
        Err(bind_error) => {
            signal_net_error(
                vm_context,
                out_error,
                &format!("UDP bind to '{host_port}' failed: {bind_error}"),
            );
            SolixCValue::from_i64(0)
        }
    }
}

pub unsafe extern "C-unwind" fn udp_socket_native_send_to(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 3 || args.is_null() {
        return SolixCValue::from_i32(0);
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let buffer_address = unsafe { (*args.add(1)).as_ref() };
    let target_address = unsafe { (*args.add(2)).as_ref() };
    let write_bytes = unsafe { read_solix_bytes(vm_context, buffer_address) };
    let target_str = unsafe { read_solix_chars(vm_context, target_address) };

    let cloned_socket = {
        let map = lock_poison_safe(&SOCKET_MAP);
        match map.get(&socket_id) {
            Some(SocketHandle::UdpSocket(socket)) => socket.try_clone().ok(),
            _ => None,
        }
    };
    if let Some(socket) = cloned_socket {
        match socket.send_to(&write_bytes, &target_str) {
            Ok(bytes_sent) => SolixCValue::from_i32(bytes_sent as i32),
            Err(send_error) => {
                signal_net_error(
                    vm_context,
                    out_error,
                    &format!("UDP send_to '{target_str}' failed: {send_error}"),
                );
                SolixCValue::from_i32(-1)
            }
        }
    } else {
        signal_net_error(
            vm_context,
            out_error,
            &format!("invalid or closed UDP socket ID {socket_id}"),
        );
        SolixCValue::from_i32(-1)
    }
}

pub unsafe extern "C-unwind" fn udp_socket_native_recv_from(
    vm_context: *mut c_void,
    args: *const SolixCValue,
    arg_count: u32,
    out_error: *mut SolixCValue,
) -> SolixCValue {
    if arg_count < 2 || args.is_null() {
        return SolixCValue::null();
    }
    let socket_id = unsafe { (*args.add(0)).as_i64() };
    let max_bytes = (unsafe { (*args.add(1)).as_i32() }.max(1) as usize).min(16 * 1024 * 1024);

    let cloned_socket = {
        let map = lock_poison_safe(&SOCKET_MAP);
        match map.get(&socket_id) {
            Some(SocketHandle::UdpSocket(socket)) => socket.try_clone().ok(),
            _ => None,
        }
    };
    if let Some(socket) = cloned_socket {
        let recv_outcome = unsafe {
            run_blocking_or_inline(vm_context, move || {
                let mut buffer = vec![0u8; max_bytes];
                socket.recv_from(&mut buffer).map(|(bytes_read, _peer_addr)| {
                    buffer.truncate(bytes_read);
                    buffer
                })
            })
        };
        match recv_outcome {
            Some(Ok(buffer)) => {
                let allocated_address = unsafe { crate::alloc_solix_bytes(vm_context, &buffer) };
                SolixCValue::from_ref(allocated_address)
            }
            Some(Err(recv_error)) => {
                signal_net_error(
                    vm_context,
                    out_error,
                    &format!("UDP recv_from failed: {recv_error}"),
                );
                SolixCValue::null()
            }
            None => {
                signal_net_error(
                    vm_context,
                    out_error,
                    "UDP recv_from failed: worker panicked",
                );
                SolixCValue::null()
            }
        }
    } else {
        signal_net_error(
            vm_context,
            out_error,
            &format!("invalid or closed UDP socket ID {socket_id}"),
        );
        SolixCValue::null()
    }
}

pub unsafe fn register_net_natives(collector: *mut c_void, callback: RegisterNativeCallback) {
    let mappings: &[(&[&str], NativeCFunctionPtr)] = &[
        (
            &[
                "TcpListener_native_bind",
                "solix_net_TcpListener_native_bind",
                "TcpListener::native_bind",
            ],
            tcp_listener_native_bind,
        ),
        (
            &[
                "TcpListener_native_accept",
                "solix_net_TcpListener_native_accept",
                "TcpListener::native_accept",
            ],
            tcp_listener_native_accept,
        ),
        (
            &[
                "TcpStream_native_connect",
                "solix_net_TcpStream_native_connect",
                "TcpStream::native_connect",
            ],
            tcp_stream_native_connect,
        ),
        (
            &[
                "TcpStream_native_connect_timeout",
                "solix_net_TcpStream_native_connect_timeout",
                "TcpStream::native_connect_timeout",
            ],
            tcp_stream_native_connect_timeout,
        ),
        (
            &[
                "TcpStream_native_write",
                "solix_net_TcpStream_native_write",
                "TcpStream::native_write",
            ],
            tcp_stream_native_write,
        ),
        (
            &[
                "TcpStream_native_read",
                "solix_net_TcpStream_native_read",
                "TcpStream::native_read",
            ],
            tcp_stream_native_read,
        ),
        (
            &[
                "TcpStream_native_set_read_timeout",
                "solix_net_TcpStream_native_set_read_timeout",
                "TcpStream::native_set_read_timeout",
                "UdpSocket_native_set_read_timeout",
                "solix_net_UdpSocket_native_set_read_timeout",
                "UdpSocket::native_set_read_timeout",
                "Socket_native_set_read_timeout",
                "solix_net_Socket_native_set_read_timeout",
                "Socket::native_set_read_timeout",
            ],
            socket_native_set_read_timeout,
        ),
        (
            &[
                "TcpStream_native_set_write_timeout",
                "solix_net_TcpStream_native_set_write_timeout",
                "TcpStream::native_set_write_timeout",
                "UdpSocket_native_set_write_timeout",
                "solix_net_UdpSocket_native_set_write_timeout",
                "UdpSocket::native_set_write_timeout",
                "Socket_native_set_write_timeout",
                "solix_net_Socket_native_set_write_timeout",
                "Socket::native_set_write_timeout",
            ],
            socket_native_set_write_timeout,
        ),
        (
            &[
                "UdpSocket_native_bind",
                "solix_net_UdpSocket_native_bind",
                "UdpSocket::native_bind",
            ],
            udp_socket_native_bind,
        ),
        (
            &[
                "UdpSocket_native_send_to",
                "solix_net_UdpSocket_native_send_to",
                "UdpSocket::native_send_to",
            ],
            udp_socket_native_send_to,
        ),
        (
            &[
                "UdpSocket_native_recv_from",
                "solix_net_UdpSocket_native_recv_from",
                "UdpSocket::native_recv_from",
            ],
            udp_socket_native_recv_from,
        ),
        (
            &[
                "TcpStream_native_close",
                "solix_net_TcpStream_native_close",
                "TcpStream::native_close",
                "TcpListener_native_close",
                "solix_net_TcpListener_native_close",
                "TcpListener::native_close",
                "UdpSocket_native_close",
                "solix_net_UdpSocket_native_close",
                "UdpSocket::native_close",
                "Socket_native_close",
                "solix_net_Socket_native_close",
                "Socket::native_close",
            ],
            socket_native_close,
        ),
    ];

    for (variants, func) in mappings {
        unsafe { register_symbol_variants(collector, callback, variants, *func) };
    }
}
