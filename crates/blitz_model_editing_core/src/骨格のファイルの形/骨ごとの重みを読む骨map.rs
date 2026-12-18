//! @explain @purpose @see 骨ごとの重みを読む骨Map: 骨格の読み方が作るときに1回だけ求めて持つ、知っている骨(今ある骨と消した骨)ごとの重みを読む骨の表。重みを読むたびには移し先を辿らず、この表から探す。
//! 骨格の読み方の中でだけ `Arc` で共有して持たれるので、`M共有される不変Data` を名乗る(設計オントロジー 2.5.3 の共通の法則3)。
//! 参照: `_doc/設計/骨格のファイルの実装の設計.md` の判断A2。

use std::collections::HashMap;

use blitz_design::M共有される不変Data;

use super::骨ごとの重みを読む骨の計算::try_calc骨ごとの重みを読む骨map;
use super::{消した骨の重みの移し先Map, 重みを読む骨, 骨格の読み方の生成Error};
use crate::{モデルの骨格, 骨の識別子};

/// @proof 骨ごとの重みを読む骨Mapとは、今ある骨と消した骨のそれぞれについて、その骨に対応する重みを読む骨(今ある骨は自分、消した骨は移し先を辿った骨か移し先が無い)を取り出せる表のことである。表に無い骨は、どこにも無い骨である。既定(`Default`)は、行の無い表である。
#[derive(Debug, Default)]
pub(super) struct 骨ごとの重みを読む骨Map(HashMap<骨の識別子, 重みを読む骨>);

impl M共有される不変Data for 骨ごとの重みを読む骨Map {}

impl 骨ごとの重みを読む骨Map {
    // @contract @explain モデルの骨格と移し先Mapの組から表を作り、組の不変条件(消した骨が今ある骨に無い・辿ると今ある骨に着くか移し先が無いかで終わる)を確認する。
    pub(super) fn try_fromモデルの骨格と移し先map(モデルの骨格: &モデルの骨格, 移し先map: &消した骨の重みの移し先Map) -> Result<Self, 骨格の読み方の生成Error> {
        Ok(Self(try_calc骨ごとの重みを読む骨map(モデルの骨格, 移し先map)?))
    }

    // @explain 骨の識別子の重みを読む骨。今ある骨でも消した骨でもなければ `None` を返す。
    pub(super) fn find重みを読む骨(&self, 骨: 骨の識別子) -> Option<重みを読む骨> {
        self.0.get(&骨).copied()
    }
}
