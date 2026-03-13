use std::sync::{mpsc, Arc};

use bitcoinkernel::ChainstateManager;

use crate::server_capnp;

pub struct IpcInterface {
    tx: mpsc::Sender<()>,
    chainstate: Arc<ChainstateManager>,
}

impl std::fmt::Debug for IpcInterface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IpcInterface").field("tx", &self.tx).finish()
    }
}

impl IpcInterface {
    pub fn new(tx: mpsc::Sender<()>, chainstate: Arc<ChainstateManager>) -> Self {
        Self { tx, chainstate }
    }
}

impl server_capnp::server::Server for IpcInterface {
    async fn echo(
        self: capnp::capability::Rc<Self>,
        params: server_capnp::server::EchoParams,
        mut results: server_capnp::server::EchoResults,
    ) -> Result<(), capnp::Error> {
        let request = params.get()?.get_msg()?;
        let msg = request.to_string()?;
        results.get().set_reply(msg);
        Ok(())
    }

    async fn shutdown(
        self: capnp::capability::Rc<Self>,
        _: server_capnp::server::ShutdownParams,
        _: server_capnp::server::ShutdownResults,
    ) -> Result<(), capnp::Error> {
        self.tx
            .send(())
            .map_err(|_| capnp::Error::failed("could not shutdown server.".to_string()))?;
        Ok(())
    }

    async fn get_best_block_height(
        self: capnp::capability::Rc<Self>,
        _: server_capnp::server::GetBestBlockHeightParams,
        mut results: server_capnp::server::GetBestBlockHeightResults,
    ) -> Result<(), capnp::Error> {
        let height = self.chainstate.active_chain().tip().height() as u64;
        results.get().set_height(height);
        Ok(())
    }
}
