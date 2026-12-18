//! @explain @see @coupled カタログで台本を指す安定IDと、カタログからの読み込み。担当する工程は、カタログと安定IDから台本のファイルを見つけて読むことである。
//! 参照: `置いた人物の名簿のカタログでの安定id.rs`(名簿の安定ID。台本は名簿と同じく世界に1つ置く)

use blitz_engine::{アセットID, カタログ};

use crate::{台本, 台本のreadError};

/// @explain @coupled カタログでこの台本を指す安定IDの文字列。書く側(アセットのコンパイラ)と読む側(ゲーム)がこの1つを使う。
pub const 台本の安定IDの文字列: &str = "world_script";

impl 台本 {
    /// @explain @contract @coupled カタログに安定ID `world_script` で載っている生成物を読む。カタログに載っていなければ無しを返す。
    /// 載っていてファイルを読めないか壊れていれば、型付きの失敗を返す。載っていないことを失敗にするかは、名簿と一緒に読む `人物の名簿と台本` が決める。
    pub(crate) fn try_カタログから読む(カタログ: &カタログ) -> Result<Option<Self>, 台本のreadError> {
        let id = アセットID::try_new(台本の安定IDの文字列)?;
        let Some(ファイル) = カタログ.パスを参照する(&id) else {
            return Ok(None);
        };
        let バイト列 = ファイル.try_readバイト列().map_err(|事由| 台本のreadError::ファイルを読めない { パス: ファイル.clone(), 事由 })?;
        Ok(Some(Self::try_from実行時のバイト列(&バイト列)?))
    }
}
