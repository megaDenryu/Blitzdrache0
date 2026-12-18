//! @explain スケールの軸ごとの倍率を、チャンネルの値として区間の式へ結び付ける(トレイト `チャンネルの値` の実装。1トレイト実装1ファイル)。式は `blitz_math` の `値の区間の式Kind::try_calc補間した倍率` である。

use blitz_math::{倍率の毎秒の接線, 値の区間の式Kind, 区間の式の計算Error, 区間内の割合, 秒, 軸ごとの倍率};

use super::trsの成分kind::TRSの成分Kind;
use super::チャンネルの値def::チャンネルの値;
use super::共通の区間の式kind::共通の区間の式Kind;

impl チャンネルの値 for 軸ごとの倍率 {
    type 接線 = 倍率の毎秒の接線;
    type 区間の式Kind = 値の区間の式Kind;

    const 成分: TRSの成分Kind = TRSの成分Kind::スケール;

    fn from共通の区間の式kind(共通の種類: 共通の区間の式Kind) -> 値の区間の式Kind {
        match 共通の種類 {
            共通の区間の式Kind::一定 => 値の区間の式Kind::一定,
            共通の区間の式Kind::線形 => 値の区間の式Kind::線形,
            共通の区間の式Kind::エルミート => 値の区間の式Kind::エルミート,
        }
    }

    fn to共通の区間の式kind(式: 値の区間の式Kind) -> 共通の区間の式Kind {
        match 式 {
            値の区間の式Kind::一定 => 共通の区間の式Kind::一定,
            値の区間の式Kind::線形 => 共通の区間の式Kind::線形,
            値の区間の式Kind::エルミート => 共通の区間の式Kind::エルミート,
        }
    }

    fn 有限か(&self) -> bool {
        self.境界用xyz配列().iter().all(|成分の値| 成分の値.is_finite())
    }

    fn zeroの接線() -> 倍率の毎秒の接線 {
        倍率の毎秒の接線::zero()
    }

    fn try_calc区間の中の値(
        式: 値の区間の式Kind, 始まり: &Self, 始まりの出の接線: &倍率の毎秒の接線, 終わり: &Self, 終わりの入りの接線: &倍率の毎秒の接線, 区間の長さ: 秒, 割合: 区間内の割合
    ) -> Result<Self, 区間の式の計算Error> {
        式.try_calc補間した倍率(始まり, 始まりの出の接線, 終わり, 終わりの入りの接線, 区間の長さ, 割合)
    }

    fn 区間を式で計算できるか(_式: 値の区間の式Kind, _始まり: &Self, _出の接線: &倍率の毎秒の接線, _終わり: &Self, _入りの接線: &倍率の毎秒の接線, _区間の長さ: 秒) -> bool {
        true
    }

    fn calc相手と同じ側へそろえた値と接線(&self, 接線: &倍率の毎秒の接線, _相手: &Self) -> (Self, 倍率の毎秒の接線) {
        (*self, *接線)
    }
}
