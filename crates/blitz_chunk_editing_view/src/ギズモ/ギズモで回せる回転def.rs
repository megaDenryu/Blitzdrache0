//! @explain @contract @purpose @see ギズモで回せる回転: 配置情報の回転の型が、ギズモの回転を変える輪をどの軸に出すかと、軸のまわりに回した新しい回転を答えるトレイトと、2つの回転の型への実装。
//! 輪は回転の型が決める。縦の軸まわりの回転は y の輪を1つ、三次元の回転は x・y・z の輪を3つ出す。傾きを表せない回転へ、傾ける輪を出さないためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の3・6。

use blitz_chunk_editing_core::{三次元の回転, 縦の軸まわりの回転, 配置情報の回転};
use blitz_editor_core::座標軸;
use blitz_math::{ラジアン, ワールド};

pub trait ギズモで回せる回転: 配置情報の回転 {
    fn 輪の軸list(&self) -> &'static [座標軸];

    /// @explain @contract ワールドの軸のまわりに、軸の正の向きから見て反時計回りへ角度だけ回した回転。その軸の輪を持たないか、結果が回転にならなければ無い。
    fn apply軸のまわりの回転(&self, 軸: 座標軸, 角度: ラジアン) -> Option<Self>;
}

impl ギズモで回せる回転 for 縦の軸まわりの回転 {
    fn 輪の軸list(&self) -> &'static [座標軸] {
        &[座標軸::Y]
    }

    fn apply軸のまわりの回転(&self, 軸: 座標軸, 角度: ラジアン) -> Option<Self> {
        (軸 == 座標軸::Y).then(|| Self::try_new((self.角度() + 角度).一周の中で最短の弧へ畳む()).ok()).flatten()
    }
}

impl ギズモで回せる回転 for 三次元の回転 {
    fn 輪の軸list(&self) -> &'static [座標軸] {
        &座標軸::全部
    }

    // @explain ワールドの軸のまわりの回転を、今の回転の後に続けて回す。
    fn apply軸のまわりの回転(&self, 軸: 座標軸, 角度: ラジアン) -> Option<Self> {
        let 差 = 軸.try_calc角度だけ回すクォータニオン::<ワールド, ワールド>(角度).ok()?;
        Some(Self::fromクォータニオン(self.クォータニオン().合成する(&差)))
    }
}
