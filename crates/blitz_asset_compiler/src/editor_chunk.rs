//! エディターが書いた版付きチャンクソースから、地面と部品建物の群と散布の群を同じチャンクへ焼く。

mod building_bake_result;
mod building_definitions;
mod building_groups;
mod identifier_seed;
mod scatter_groups;
mod scene;
mod source;

use blitz_engine::{アセットID, チャンク座標};

use crate::compile::コンパイル済みシーン;
use crate::error::アセットのコンパイルError;
use crate::scene_compiler::ソースアセットのコンパイル係;

pub(crate) use source::エディターチャンクソース;

impl ソースアセットのコンパイル係<'_> {
    pub(crate) fn try_エディターチャンクをコンパイルする(&self, id: &アセットID, 所有チャンク: チャンク座標) -> Result<コンパイル済みシーン, アセットのコンパイルError> {
        let マニフェスト = self.try_安定idが指すソースのファイルを参照する(id)?;
        let ソース = エディターチャンクソース::try_ファイルから読む(マニフェスト)?;
        let 組み立て = self.try_エディターチャンクのシーンを組み立てる(&ソース, 所有チャンク, マニフェスト.外部の道具へ渡すパス().to_path_buf())?;
        コンパイル済みシーン::try_組み立てたシーンから焼く(組み立て)
    }
}
