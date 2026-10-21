//! 同じ束IDの束を新しい内容へ入れ替える操作。触れるのは`チャンク一覧`と`破棄待ち`の2つと、中身が変わったことを知らせる`世代`だけであり、
//! 追加と解除が持つ規律をそのまま使う。
//!
//! 新しい束のGPU資源を先に作り、成功したときにだけ旧い束を破棄待ちへ移す。追加と解除を呼び出し元が並べる形にすると、
//! 新しい束の確保が失敗したときに旧い束を既に外しており、描くものが1つも無い状態が残る。
//! 登録の無い番号は資源を1つも作る前に拒む。受けると差し替えでなく新しい束の追加になる。
//! 束へ付けたスキンと布は差し替えで外さない。付けたものを外すのは描画束の解除だけであり、差し替えは同じ番号の束を残す。

use super::super::create::束追加材料;
use super::super::シーン描画資源;
use super::super::チャンク描画資源def::チャンク描画資源;
use crate::draw_bundle_id::描画束ID;
use crate::error::{シーンの差し替えError, レンダラーError};
use crate::renderer::描画束置き場def::描画対象に付けたスキンと布def::スキンと布の資源;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::描画対象素材def::描画対象素材;

impl シーン描画資源 {
    pub(in crate::renderer) fn try_set束(&mut self, 確保係: &GPU資源の確保係<'_>, 材料: 束追加材料<'_>, id: 描画束ID, 描画対象一覧: &[描画対象素材]) -> Result<(), レンダラーError> {
        if !self.チャンク一覧.iter().any(|束| 束.id() == id) {
            return Err(シーンの差し替えError::登録の無い描画束(id).into());
        }
        let 新しい束 = チャンク描画資源::try_new(確保係, 材料, id, self.次の束の版, 描画対象一覧)?;
        self.次の束の版 += 1;
        self.束を解除予約する(id, スキンと布の資源::default());
        self.チャンク一覧.push(新しい束);
        self.世代 = self.世代.次の世代();
        Ok(())
    }
}
