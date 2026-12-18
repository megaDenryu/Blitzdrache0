//! @explain 世界が宣言するアセット1件の名前・ソース・焼き方を表す値。

use super::ソースKind;
use crate::ソースアセットのパスdef::宣言したソース;

/// @explain 世界へ焼くアセット1件の宣言。`必須か`はソースが無いときに失敗させるかどうかである。
/// `実行時へ焼くか`が偽の定義は、他のアセットが素材として読むだけのソースであり、コンパイル時カタログへは載るが実行時形式は作らない。
/// `ソース`はソースルートの下の宣言したファイルを選ぶ値であり、宣言側は起点の実パスを持たない。
pub(in super::super) struct アセット定義 {
    pub(in super::super) 名前: &'static str,
    pub(in super::super) ソース: 宣言したソース,
    pub(in super::super) 必須か: bool,
    pub(in super::super) 実行時へ焼くか: bool,
    pub(in super::super) 種別: ソースKind,
}
