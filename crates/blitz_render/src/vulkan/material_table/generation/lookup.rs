//! 資源表世代の中で材質IDからレコードを引く操作。触れるのは世代番号・材質レコード列・材質別レコード添字の3つだけであり、
//! 画像集合にも束縛先にも触れない。
//!
//! 不変条件: 生の添字が外へ出るのは、束縛する世代と参照の世代が同じであることを確かめた後だけである。
//! 確かめずに渡すと、世代を作り直した後の表で旧い添字が別の材質を指す
//! (参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「材質レコードとテクスチャ台帳」)。

use crate::error::材質資源表Error;

use super::資源表世代;
use crate::vulkan::material_table::generation_record::世代内材質レコード;
use crate::vulkan::material_table::generation_resolution::世代内材質解決;
use crate::vulkan::material_table::material_gpu_reference::材質GPU参照;
use crate::vulkan::material_table::material_id::大域材質ID;
use crate::vulkan::material_table::record_index::材質レコード添字;

impl<画像, 付属> 資源表世代<画像, 付属> {
    /// 永続する束が持つ材質IDを、この世代の中での位置へ解決する。
    pub(crate) fn try_解決する(&self, 材質id: 大域材質ID) -> Result<材質GPU参照, 材質資源表Error> {
        let Some(解決) = self.材質別解決.get(&材質id) else {
            return Err(材質資源表Error::未知の材質ID { 材質id: 材質id.値() });
        };
        Ok(材質GPU参照::new(self.世代id(), *解決))
    }

    /// 描画発行の描画定数とパイプラインの選択を作るときに、束縛するこの世代と参照の世代が同じであることを確かめてから中身を渡す。
    pub(crate) fn try_描画へ渡す解決(&self, 参照: 材質GPU参照) -> Result<世代内材質解決, 材質資源表Error> {
        if 参照.世代id() != self.世代id() {
            return Err(材質資源表Error::異世代の混在 {
                参照の世代: 参照.世代id().番号(),
                束縛する世代: self.世代id().番号(),
            });
        }
        Ok(参照.解決())
    }

    pub(crate) fn レコード(&self, 添字: 材質レコード添字) -> Option<&世代内材質レコード> {
        self.材質レコード列.get(添字.配列添字())
    }

    /// 公開中の世代の要約と、世代の状態遷移の検査が数える。
    pub(crate) fn 材質件数(&self) -> usize {
        self.材質レコード列.len()
    }
}
