//! @explain @see ギズモで変えられる大きさ: 配置情報の大きさの型が、ギズモの大きさを変える線をどの軸に出すかと、軸の倍率に比を掛けた新しい大きさを答えるトレイトと、2つの大きさの型への実装。
//! 線は大きさの型が決める。`大きさなし` は取っ手を出さず、軸ごとの大きさは x・y・z の線を3本出す。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3・6。

use blitz_chunk_editing_core::{大きさなし, 軸ごとの大きさ, 配置情報の大きさ};
use blitz_editor_core::座標軸;

/// @purpose @contract @see 軸の倍率の下限。動かしすぎて0や負の倍率にならないための値であり、「配置情報の約束」の「ギズモ」の6が決める。
const 倍率の下限: f32 = 0.01;

pub trait ギズモで変えられる大きさ: 配置情報の大きさ {
    fn 線の軸list(&self) -> &'static [座標軸];

    /// @explain @contract 軸の倍率に比(無次元の量)を掛け、倍率の下限(0.01)を下回らないよう揃えた大きさ。その軸の線を持たないか、結果が大きさにならなければ無い。
    fn apply軸の倍率比(&self, 軸: 座標軸, 比: f32) -> Option<Self>;
}

impl ギズモで変えられる大きさ for 大きさなし {
    fn 線の軸list(&self) -> &'static [座標軸] {
        &[]
    }

    fn apply軸の倍率比(&self, _軸: 座標軸, _比: f32) -> Option<Self> {
        None
    }
}

impl ギズモで変えられる大きさ for 軸ごとの大きさ {
    fn 線の軸list(&self) -> &'static [座標軸] {
        &座標軸::全部
    }

    fn apply軸の倍率比(&self, 軸: 座標軸, 比: f32) -> Option<Self> {
        let 倍率 = self.軸の倍率(軸) * 比;
        倍率.is_finite().then(|| self.try_with軸の倍率(軸, 倍率.max(倍率の下限)).ok()).flatten()
    }
}
