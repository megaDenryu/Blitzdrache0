//! 保存する型のリリースバージョンと開発バージョンの組。

use blitz_design::{MValueObject, M不変Data};

/// 保存の形のバージョンとは、リリース時点の番号と、その後に保存する型を変えた回数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct 保存の形のバージョン {
    リリースバージョン: u32,
    開発バージョン: u32,
}

impl M不変Data for 保存の形のバージョン {}
impl MValueObject for 保存の形のバージョン {}

impl 保存の形のバージョン {
    /// 形式の宣言、またはファイルから読んだ2つの番号から作る。
    pub const fn new(リリースバージョン: u32, 開発バージョン: u32) -> Self {
        Self {
            リリースバージョン, 開発バージョン
        }
    }

    /// 16ビットで書く形式の2つの番号から作る。
    pub const fn from16ビットの番号の組(リリースバージョン: u16, 開発バージョン: u16) -> Self {
        let [下位, 上位] = リリースバージョン.to_le_bytes();
        let リリースバージョン = u32::from_le_bytes([下位, 上位, 0, 0]);
        let [下位, 上位] = 開発バージョン.to_le_bytes();
        let 開発バージョン = u32::from_le_bytes([下位, 上位, 0, 0]);
        Self::new(リリースバージョン, 開発バージョン)
    }

    /// オーナーがリリースすると決めた時点の番号。
    pub const fn リリースバージョン(&self) -> u32 {
        self.リリースバージョン
    }

    /// リリースバージョンを決めた後に、保存する型を変えた回数。
    pub const fn 開発バージョン(&self) -> u32 {
        self.開発バージョン
    }

    /// 16ビットで書く定数を番号の組へ変える。収まらない定数はコードの誤りとして止める。
    pub const fn to16ビットの番号の組(&self) -> (u16, u16) {
        let [下位, 上位, 第3, 第4] = self.リリースバージョン.to_le_bytes();
        assert!(第3 == 0 && 第4 == 0, "16ビットで書くリリースバージョンはu16に収まらなければならない");
        let リリースバージョン = u16::from_le_bytes([下位, 上位]);
        let [下位, 上位, 第3, 第4] = self.開発バージョン.to_le_bytes();
        assert!(第3 == 0 && 第4 == 0, "16ビットで書く開発バージョンはu16に収まらなければならない");
        (リリースバージョン, u16::from_le_bytes([下位, 上位]))
    }
}

impl std::fmt::Display for 保存の形のバージョン {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "リリースバージョン{}・開発バージョン{}", self.リリースバージョン, self.開発バージョン)
    }
}
