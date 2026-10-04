//! 世界級の遠景の有無だけから、影の距離区分の割り当てを選ぶ純粋な判断。
//! この値は世界の種類・カタログの型・計測の起動指定・報告を知らない。使い手は`band_decision`だけであり、
//! ゲームの型を知らないため、見え方の描画入力の組み立ての層へ移す工程でそのまま移せる。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「残りの作業」

use blitz_render::cascade::距離区分の割り当て;

#[derive(Clone, Copy)]
pub(super) enum 世界級の遠景の有無 {
    遠景がある,
    遠景が無い,
}

impl 世界級の遠景の有無 {
    pub(super) fn 生成する(世界級の遠景があるか: bool) -> Self {
        if 世界級の遠景があるか { Self::遠景がある } else { Self::遠景が無い }
    }

    // 遠景が無い世界の検収用の距離と起動引数の上書きを保つため、既定へ戻す割り当ては返さない。
    pub(super) fn 距離区分の割り当ての上書きを選ぶ(&self) -> Option<距離区分の割り当て> {
        match self {
            Self::遠景がある => Some(blitz_appearance::大規模世界の距離区分の割り当てを作る()),
            Self::遠景が無い => None,
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::世界級の遠景の有無;

    #[test]
    fn 世界級の遠景があるときだけ既存の明示境界の割り当てを選ぶ() {
        assert!(世界級の遠景の有無::生成する(false).距離区分の割り当ての上書きを選ぶ().is_none());
        let 割り当て = 世界級の遠景の有無::生成する(true).距離区分の割り当ての上書きを選ぶ().unwrap();
        assert_eq!(format!("{割り当て:?}"), format!("{:?}", blitz_appearance::大規模世界の距離区分の割り当てを作る()));
    }
}
