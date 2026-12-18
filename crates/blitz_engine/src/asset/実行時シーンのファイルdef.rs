//! @explain @purpose カタログが指す実行時シーンのファイル1本を指す型。安定IDから作り、読むとシーンデータになる。
//!
//! カタログとIDを毎回持ち回らずこの型を作るのは、読み込みを要求してから実際に読むまでに間が空く経路
//! (ストリーミングのワーカーへ投げる読込ジョブ)があり、その間はどのファイルを読むかだけが決まっているためである。

use super::catalog::カタログ;
use super::id::アセットID;
use super::シーンデータdef::シーンデータ;
use super::実行時シーンのread_error::実行時シーンのreadError;
use super::実行時形式::try_実行時形式からシーンを読む;
use super::実行時形式のファイルdef::実行時形式のファイル;

#[path = "実行時シーンのファイルdef/content.rs"]
mod content;
pub use content::実行時シーンの内容;

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 実行時シーンのファイル(実行時形式のファイル);

impl 実行時シーンのファイル {
    /// @explain @purpose カタログが安定IDへ対応付けたファイル。登録が無ければ値なしを返す。
    ///
    /// 登録の不在をここで失敗にしないのは、不在が何を意味するかを呼び出し側の語彙が決めるためである。
    /// 起動時とホットリロードは`実行時シーンのreadError`の未登録として、ストリーミングは`チャンクのreadError`の
    /// 未登録として、それぞれ自分の語彙で言う。
    pub fn fromカタログの安定id(カタログ: &カタログ, id: &アセットID) -> Option<Self> {
        カタログ.パスを参照する(id).map(|ファイル| Self(実行時形式のファイル::fromファイル(ファイル)))
    }

    pub fn try_読み込む(&self) -> Result<シーンデータ, 実行時シーンのreadError> {
        self.try_内容を読み込む()?.try_シーンデータへ読む()
    }

    pub fn try_内容を読み込む(&self) -> Result<実行時シーンの内容, 実行時シーンのreadError> {
        実行時シーンの内容::try_ファイルから読み込む(self.0.clone())
    }

    /// @explain @purpose 読み込みと同時に、読んだバイト数を返す。ストリーミングの計器が1チャンクあたりの読込量を数える。
    pub(crate) fn try_読み込んで読み込んだバイト数も返す(&self) -> Result<(シーンデータ, usize), 実行時シーンのreadError> {
        let 内容 = self.try_内容を読み込む()?;
        let 読込バイト数 = 内容.バイト数();
        let シーン = 内容.try_シーンデータへ読む()?;
        Ok((シーン, 読込バイト数))
    }
}
