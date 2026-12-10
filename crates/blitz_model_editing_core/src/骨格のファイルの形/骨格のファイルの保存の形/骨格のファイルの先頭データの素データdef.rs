// 骨格のファイルの先頭データの素データ: 骨格のファイルの先頭データに書く JSON。アセットの識別子(32桁の小文字の16進の表記)・骨の列(深さ優先の先行順で、兄弟は足した順)・消した骨の重みの移し先Mapの行の列(消した骨の識別子の順)を持つ。塊は持たない。
// 骨格のファイルは小さいので、全部を先頭データに書く。アセットの識別子の表は、プロジェクトを開くときに各ファイルの先頭データだけを読むので、骨の列も一緒に読まれるが、骨の数は上限が 65,536 であり、プレハブの区画のように大きくならない。
// 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A3、`.claude/規約/保存の形のバージョン.md`。

use blitz_editor_core::{アセットの識別子, アセットの識別子の生成Error};
use serde::{Deserialize, Serialize};

use super::{骨格のファイルのreadError, 骨格のファイルの値の確認Error};
use crate::保存の形::骨素データ;
use crate::骨格のファイルの形::{消した骨の重みの移し先, 消した骨の重みの移し先Map, 消した骨の重みの移し先の行, 骨格のファイル};
use crate::{モデルの骨格, 骨の識別子};

#[derive(Serialize, Deserialize)]
pub(crate) struct 骨格のファイルの先頭データの素データ {
    アセットの識別子: String,
    骨list: Vec<骨素データ>,
    移し先list: Vec<移し先の行素データ>,
}

// 移し先の行素データとは、消した骨の重みの移し先Mapの1行(消した骨の識別子と、移し先の骨の識別子か無い)の保存の形のことである。
#[derive(Serialize, Deserialize)]
struct 移し先の行素データ {
    消した骨: u32,
    移し先: Option<u32>,
}

impl 骨格のファイルの先頭データの素データ {
    // 骨格のファイルから、先頭データの素データを作る。
    pub(super) fn from骨格のファイル(ファイル: &骨格のファイル) -> Self {
        let 読み方 = ファイル.骨格の読み方();
        Self {
            アセットの識別子: ファイル.アセットの識別子().to表記(),
            骨list: 読み方.モデルの骨格().骨list().iter().map(骨素データ::from骨).collect(),
            移し先list: 読み方
                .移し先map()
                .iter行()
                .map(|行| 移し先の行素データ {
                    消した骨: 行.消した骨().番号(),
                    移し先: match 行.移し先() {
                        消した骨の重みの移し先::骨へ移す(移し先) => Some(移し先.番号()),
                        消した骨の重みの移し先::移し先が無い => None,
                    },
                })
                .collect(),
        }
    }

    pub(crate) fn toバイト列(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_else(|理由| panic!("骨格のファイルの先頭データの素データは JSON へ書ける(書けなかったのはバグである): {理由}"))
    }

    pub(crate) fn try_parseバイト列(バイト列: &[u8]) -> Result<Self, 骨格のファイルのreadError> {
        Ok(serde_json::from_slice(バイト列)?)
    }

    // 先頭データに書いてあるアセットの識別子。32桁の16進の表記でなければ断る。
    pub(crate) fn try_toアセットの識別子(&self) -> Result<アセットの識別子, アセットの識別子の生成Error> {
        アセットの識別子::try_from表記(&self.アセットの識別子)
    }

    // アセットの識別子だけを替えた先頭データの素データ。ほかの項目は変えない。
    #[must_use]
    pub(crate) fn withアセットの識別子(self, 識別子: アセットの識別子) -> Self {
        Self {
            アセットの識別子: 識別子.to表記(),
            ..self
        }
    }

    // 値を確かめて骨格のファイルを作る。骨を1本ずつ確かめ、モデルの骨格の不変条件と、移し先Mapと組にした骨格の読み方の不変条件を確かめる。
    pub(super) fn try_into骨格のファイル(self) -> Result<骨格のファイル, 骨格のファイルの値の確認Error> {
        let アセットの識別子 = self.try_toアセットの識別子()?;
        let 骨list = self.骨list.iter().map(骨素データ::try_to骨).collect::<Result<Vec<_>, _>>()?;
        let モデルの骨格 = モデルの骨格::try_from骨list(骨list)?;
        let 移し先map = 消した骨の重みの移し先Map::from行list(self.移し先list.iter().map(移し先の行素データ::to行));
        if self.移し先list.len() != 移し先map.行の数() {
            return Err(骨格のファイルの値の確認Error::消した骨の行が重なる);
        }
        Ok(骨格のファイル::try_fromアセットの識別子とモデルの骨格と移し先map(アセットの識別子, モデルの骨格, 移し先map)?)
    }
}

impl 移し先の行素データ {
    // 消した骨の重みの移し先Mapの1行にする。移し先が無ければ、根の骨を消した行である。
    fn to行(&self) -> 消した骨の重みの移し先の行 {
        let 移し先 = 消した骨の重みの移し先::from消した骨の親(self.移し先.map(骨の識別子::from番号));
        消した骨の重みの移し先の行::from消した骨と移し先(骨の識別子::from番号(self.消した骨), 移し先)
    }
}
