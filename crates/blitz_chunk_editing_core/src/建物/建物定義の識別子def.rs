//! @explain @coupled @contract @see 建物定義の識別子: 置ける建物の外形定義の表にある1種類を指す名前。表の3件だけを選択肢に持つため、この型の値を持つ配置は、必ず表にある定義を指す。
//! 保存の形とブラウザ版のカタログの名前(`frame_house_one_bay` など)は `表記` が返し、棚のボタンの表示名は `表示名` が返す。どちらもアセットコンパイラの建物定義の正本(`crates/blitz_asset_compiler/src/実行時形式へのコンパイル/建物外形カタログdef/建物定義の正本def.rs`)から写した。
//! 保存の形から読むときに表に無い名前を見つけたら、未知の建物定義として開くのを拒む(`_doc/設計/ネイティブ版エディター基盤.md`「区画の内容」の建物の区画)。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの識別子;

use crate::{建物の確認Error, 建物外形定義, 画面に出す名前};

/// @explain 建物定義の識別子とは、置ける建物の外形定義の表にある、屋根を載せた一間四方の家・屋根を載せた二段の家・煙突を付けた一間四方の家のどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 建物定義の識別子 {
    /// @explain 屋根を載せた一間四方の家(`frame_house_one_bay`)。
    屋根を載せた一間四方の家,
    /// @explain 屋根を載せた二段の家(`frame_house_two_story`)。
    屋根を載せた二段の家,
    /// @explain 煙突を付けた一間四方の家(`frame_house_chimney`)。
    煙突を付けた一間四方の家,
}

impl M不変Data for 建物定義の識別子 {}
impl MValueObject for 建物定義の識別子 {}

impl 建物定義の識別子 {
    /// @explain 全部の識別子を、棚に並べる順に並べたもの。
    pub const 全部: [Self; 3] = [Self::屋根を載せた一間四方の家, Self::屋根を載せた二段の家, Self::煙突を付けた一間四方の家];

    /// @explain 名前の表記。保存の形へ書くときと、建物の識別子を組むときに使う。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::屋根を載せた一間四方の家 => "frame_house_one_bay",
            Self::屋根を載せた二段の家 => "frame_house_two_story",
            Self::煙突を付けた一間四方の家 => "frame_house_chimney",
        }
    }

    /// @explain 棚のボタンに出す表示名。
    pub fn 表示名(self) -> &'static str {
        match self {
            Self::屋根を載せた一間四方の家 => "屋根を載せた一間四方の家",
            Self::屋根を載せた二段の家 => "屋根を載せた二段の家",
            Self::煙突を付けた一間四方の家 => "煙突を付けた一間四方の家",
        }
    }

    /// @explain 表記が表のどれかの名前と同じなら、その識別子。表に無い表記なら無い。保存の形から読むときに使う。
    pub fn find表記(表記: &str) -> Option<Self> {
        Self::全部.into_iter().find(|識別子| 識別子.表記() == 表記)
    }

    /// @explain @coupled その識別子の建物の定義の、見た目のプレハブのアセットの識別子。置いた建物の見た目のプレハブのアセットの識別子は、この1か所から導く。見た目のプレハブがプロジェクトにあるかは、この値を知っているだけでは分からない。
    pub fn 見た目のプレハブのアセットの識別子(self) -> アセットの識別子 {
        建物外形定義::識別子の定義を返す(self).見た目のプレハブのアセットの識別子()
    }

    /// @explain 置いたときの画面に出す名前 `<表示名> <番号>`。
    pub fn try_to置いたときの名前(self, 番号: u32) -> Result<画面に出す名前, 建物の確認Error> {
        画面に出す名前::try_new(format!("{} {番号}", self.表示名())).map_err(建物の確認Error::名前が不正)
    }
}
