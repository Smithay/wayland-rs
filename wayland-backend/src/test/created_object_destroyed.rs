use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

use super::*;

// Object data of the secondary, counting how many times it was notified of its destruction
struct ChildData(AtomicUsize);

// Global data destroying the secondary created by get_secondary before returning its object data
struct ServerData(Arc<ChildData>);

macro_rules! impl_server_objectdata {
    ($server_backend:tt) => {
        impl $server_backend::ObjectData<()> for ServerData {
            fn request(
                self: Arc<Self>,
                handle: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                msg: OwnedMessage<$server_backend::ObjectId>,
            ) -> Option<Arc<dyn $server_backend::ObjectData<()>>> {
                assert_eq!(msg.opcode, 1, "only get_secondary is expected");
                let [OwnedArgument::NewId(ref secondary)] = msg.args[..] else {
                    panic!("Unexpected arguments for get_secondary: {:?}", msg.args);
                };
                // Same as sending a destructor event on the new object (e.g. wl_callback.done)
                handle.destroy_object::<()>(secondary).unwrap();
                Some(self.0.clone())
            }

            fn destroyed(
                self: Arc<Self>,
                _: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                _: &$server_backend::ObjectId,
            ) {
            }
        }

        impl $server_backend::GlobalHandler<()> for ServerData {
            fn bind(
                self: Arc<Self>,
                _: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                _: &$server_backend::GlobalId,
                _: &$server_backend::ObjectId,
            ) -> Arc<dyn $server_backend::ObjectData<()>> {
                self
            }
        }

        impl $server_backend::ObjectData<()> for ChildData {
            fn request(
                self: Arc<Self>,
                _: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                msg: OwnedMessage<$server_backend::ObjectId>,
            ) -> Option<Arc<dyn $server_backend::ObjectData<()>>> {
                panic!("Unexpected request on a destroyed secondary: {msg:?}");
            }

            fn destroyed(
                self: Arc<Self>,
                _: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                _: &$server_backend::ObjectId,
            ) {
                self.0.fetch_add(1, Ordering::AcqRel);
            }
        }
    };
}

impl_server_objectdata!(server_rs);
impl_server_objectdata!(server_sys);

// Global handler destroying the object it is binding before returning its object data
struct DestroyingGlobal(Arc<ChildData>);

macro_rules! impl_destroying_global {
    ($server_backend:tt) => {
        impl $server_backend::GlobalHandler<()> for DestroyingGlobal {
            fn bind(
                self: Arc<Self>,
                handle: &$server_backend::Handle,
                _: &mut (),
                _: &$server_backend::ClientId,
                _: &$server_backend::GlobalId,
                object_id: &$server_backend::ObjectId,
            ) -> Arc<dyn $server_backend::ObjectData<()>> {
                handle.destroy_object::<()>(object_id).unwrap();
                self.0.clone()
            }
        }
    };
}

impl_destroying_global!(server_rs);
impl_destroying_global!(server_sys);

expand_test!(destroy_object_in_creating_request, {
    let (tx, rx) = std::os::unix::net::UnixStream::pair().unwrap();
    let server = server_backend::Backend::new().unwrap();
    let _client_id = server.handle().insert_client(rx, Arc::new(())).unwrap();
    let client = client_backend::Backend::connect(tx).unwrap();

    let child_data = Arc::new(ChildData(AtomicUsize::new(0)));
    server.handle().create_global(
        &interfaces::TEST_GLOBAL_INTERFACE,
        2,
        Arc::new(ServerData(child_data.clone())),
    );

    // get the registry client-side
    let client_display = client.display_id();
    let registry_id = client
        .send_request(
            message!(&client_display, 1, [Argument::NewId(client_backend::ObjectId::null())],),
            Some(Arc::new(DoNothingData)),
            Some((&interfaces::WL_REGISTRY_INTERFACE, 1)),
        )
        .unwrap();
    // create the test global
    let test_global_id = client
        .send_request(
            message!(
                &registry_id,
                0,
                [
                    Argument::Uint(1),
                    Argument::Str(Some(Box::new(interfaces::TEST_GLOBAL_INTERFACE.name))),
                    Argument::Uint(2),
                    Argument::NewId(client_backend::ObjectId::null()),
                ],
            ),
            Some(Arc::new(DoNothingData)),
            Some((&interfaces::TEST_GLOBAL_INTERFACE, 2)),
        )
        .unwrap();
    // create a secondary, which the server destroys while handling this very request
    client
        .send_request(
            message!(
                &test_global_id,
                1, // get_secondary
                [Argument::NewId(client_backend::ObjectId::null())],
            ),
            Some(Arc::new(DoNothingData)),
            Some((&interfaces::SECONDARY_INTERFACE, 2)),
        )
        .unwrap();

    client.flush().unwrap();
    server.dispatch_all_clients(&mut ()).unwrap();
    server.flush(None).unwrap();

    // the object data returned for the destroyed secondary must be notified exactly once,
    // and must not be kept alive by the backend
    assert_eq!(child_data.0.load(Ordering::Acquire), 1);
    assert_eq!(Arc::strong_count(&child_data), 2);
});

expand_test!(destroy_object_in_bind, {
    let (tx, rx) = std::os::unix::net::UnixStream::pair().unwrap();
    let server = server_backend::Backend::new().unwrap();
    let _client_id = server.handle().insert_client(rx, Arc::new(())).unwrap();
    let client = client_backend::Backend::connect(tx).unwrap();

    let child_data = Arc::new(ChildData(AtomicUsize::new(0)));
    server.handle().create_global(
        &interfaces::TEST_GLOBAL_INTERFACE,
        1,
        Arc::new(DestroyingGlobal(child_data.clone())),
    );

    // get the registry client-side
    let client_display = client.display_id();
    let registry_id = client
        .send_request(
            message!(&client_display, 1, [Argument::NewId(client_backend::ObjectId::null())],),
            Some(Arc::new(DoNothingData)),
            Some((&interfaces::WL_REGISTRY_INTERFACE, 1)),
        )
        .unwrap();
    // bind the test global, which the server destroys while binding it
    client
        .send_request(
            message!(
                &registry_id,
                0,
                [
                    Argument::Uint(1),
                    Argument::Str(Some(Box::new(interfaces::TEST_GLOBAL_INTERFACE.name))),
                    Argument::Uint(1),
                    Argument::NewId(client_backend::ObjectId::null()),
                ],
            ),
            Some(Arc::new(DoNothingData)),
            Some((&interfaces::TEST_GLOBAL_INTERFACE, 1)),
        )
        .unwrap();

    client.flush().unwrap();
    server.dispatch_all_clients(&mut ()).unwrap();
    server.flush(None).unwrap();

    assert_eq!(child_data.0.load(Ordering::Acquire), 1);
    assert_eq!(Arc::strong_count(&child_data), 2);
});
