//! エディターが書いた版付きチャンクソースから、地面と部品建物の群と散布の群を同じチャンクへ焼く。

#[path = "エディターチャンク/建物配置の書き出しdef.rs"]
mod 建物配置の書き出しdef;
#[path = "エディターチャンク/形式版4のチャンクの書き出しdef.rs"]
mod 形式版4のチャンクの書き出しdef;
#[path = "エディターチャンク/散布の個体の書き出しdef.rs"]
mod 散布の個体の書き出しdef;
#[path = "エディターチャンク/散布の群の書き出しdef.rs"]
mod 散布の群の書き出しdef;
#[path = "エディターチャンク/整形済みjsonへの変換errordef.rs"]
mod 整形済みjsonへの変換errordef;

pub use 建物配置の書き出しdef::建物配置の書き出し;
pub use 形式版4のチャンクの書き出しdef::{エディターチャンクソースに書く形式版, 形式版4のチャンクの書き出し};
pub use 散布の個体の書き出しdef::散布の個体の書き出し;
pub use 散布の群の書き出しdef::散布の群の書き出し;
pub use 整形済みjsonへの変換errordef::整形済みJSONへの変換Error;

#[path = "エディターチャンク/scene.rs"]
mod scene;
#[path = "エディターチャンク/source.rs"]
mod source;
#[path = "エディターチャンク/エディター建物の群.rs"]
mod エディター建物の群;
#[path = "エディターチャンク/チャンクが焼く建物def.rs"]
mod チャンクが焼く建物def;
#[path = "エディターチャンク/建物を焼いた結果def.rs"]
mod 建物を焼いた結果def;
#[path = "エディターチャンク/散布の群.rs"]
mod 散布の群;
#[path = "エディターチャンク/配置識別子の混合の種.rs"]
mod 配置識別子の混合の種;

use blitz_engine::{アセットID, チャンク座標};

use crate::compile::コンパイル済みシーン;
use crate::error::アセットのコンパイルError;
use crate::ソースアセットのコンパイル係def::ソースアセットのコンパイル係;

pub(crate) use source::エディターチャンクソース;

impl ソースアセットのコンパイル係<'_> {
    pub(crate) fn try_エディターチャンクをコンパイルする(&self, id: &アセットID, 所有チャンク: チャンク座標) -> Result<コンパイル済みシーン, アセットのコンパイルError> {
        let マニフェスト = self.try_安定idが指すソースのファイルを参照する(id)?;
        let ソース = エディターチャンクソース::try_ファイルから読む(マニフェスト)?;
        let 組み立て = self.try_エディターチャンクのシーンを組み立てる(&ソース, 所有チャンク, マニフェスト.外部の道具へ渡すパス().to_path_buf())?;
        コンパイル済みシーン::try_組み立てたシーンから焼く(組み立て)
    }
}
