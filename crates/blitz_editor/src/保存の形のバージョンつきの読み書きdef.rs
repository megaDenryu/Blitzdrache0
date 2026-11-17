//! 保存の形のバージョンつきの読み書きdef: JSON の形式が、リリースバージョンと開発バージョンの組を読み書きする手続きを持つ共有の module。
//! 各形式の保存の形の構造体は組の欄を持たず、読み書きする組の定数をこの module の2つの関数へ渡すだけにする。組を調べ忘れる形を作れないようにするためである。
//! 読むときは、組の欄だけを先に読み、`check読み込み可能` を通った内容だけを本体として読む。書くときは、組の欄と本体を同じ最上位の JSON に並べる。
//! 参照: `.claude/規約/保存の形の版.md`、`_doc/設計/保存の形のバージョンの組への移し替えの実装の設計.md` の2.4。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::{リリースバージョンの番号, 保存の形のバージョン, 保存の形のバージョンの確認Error, 読み書きする保存の形のバージョン, 開発バージョンの番号};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// JSON の書き方とは、保存の形のバージョンの欄を付けて書くときの、JSON の整え方の選択肢のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum JSONの書き方 {
    /// 字下げと改行で整えた JSON。ファイルへ書く。
    整形,
    /// 末尾に改行を付けた、改行を含まない1行の JSON。前に出す頼みの通信で送る。
    改行つき1行,
}

impl M不変Data for JSONの書き方 {}
impl MValueObject for JSONの書き方 {}

/// 組の欄とは、JSON の最上位に書く、リリースバージョンと開発バージョンの2つの欄のことである。`開発バージョン` の別名 `版` と、`リリースバージョン` の既定値0は、前の書き方のファイル `{"版": N, ...}` を (0, N) として読むためにあり、移行ではない。
#[derive(Serialize, Deserialize)]
struct 組の欄 {
    #[serde(rename = "リリースバージョン", default)]
    リリースバージョン: u32,
    #[serde(rename = "開発バージョン", alias = "版")]
    開発バージョン: u32,
}

impl 組の欄 {
    fn from保存の形のバージョン(組: 保存の形のバージョン) -> Self {
        Self {
            リリースバージョン: 組.リリースバージョン().番号(),
            開発バージョン: 組.開発バージョン().番号(),
        }
    }

    fn to保存の形のバージョン(&self) -> 保存の形のバージョン {
        保存の形のバージョン::fromリリースバージョンと開発バージョン(リリースバージョンの番号::from番号(self.リリースバージョン), 開発バージョンの番号::from番号(self.開発バージョン))
    }
}

/// 組の欄と本体を同じ最上位に並べて書くための、書く側だけの形。
#[derive(Serialize)]
struct 組つきで書く形<'a, 形> {
    #[serde(flatten)]
    組: 組の欄,
    #[serde(flatten)]
    本体: &'a 形,
}

/// 内容(JSON)から、組を先に確かめて本体を読む。読み書きする組と違うなら、本体を読まずに組で断る。組の欄は本体の型にとって知らない欄であり、読み飛ばされる。
pub(crate) fn try_parse内容<形, 失敗>(読み書きするバージョン: 読み書きする保存の形のバージョン, 内容: &[u8]) -> Result<形, 失敗>
where
    形: DeserializeOwned,
    失敗: From<serde_json::Error> + From<保存の形のバージョンの確認Error>,
{
    let 読んだ組 = serde_json::from_slice::<組の欄>(内容)?.to保存の形のバージョン();
    読み書きするバージョン.check読み込み可能(読んだ組)?;
    Ok(serde_json::from_slice(内容)?)
}

/// 本体に、読み書きする組の欄を付けて、指定の書き方の JSON にする。
pub(crate) fn to内容<形: Serialize>(読み書きするバージョン: 読み書きする保存の形のバージョン, 形: &形, 書き方: JSONの書き方) -> serde_json::Result<Vec<u8>> {
    let 書く形 = 組つきで書く形 {
        組: 組の欄::from保存の形のバージョン(読み書きするバージョン.書き込むバージョン()),
        本体: 形,
    };
    match 書き方 {
        JSONの書き方::整形 => serde_json::to_vec_pretty(&書く形),
        JSONの書き方::改行つき1行 => {
            let mut 行 = serde_json::to_vec(&書く形)?;
            行.push(b'\n');
            Ok(行)
        }
    }
}
