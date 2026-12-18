//! @explain 大域世界とチャンクの編集資源(区画割り・散布・マテリアル台帳)と、その操作コマンドの
//! 型宣言の一覧。`編集資源契約.ts`へ出す宣言のうち、地形の編集の道具が使う分をこのモジュールが所有する。

use ts_rs::{Config, TS};

pub(super) fn 大域とチャンクの編集の型宣言一覧(設定: &Config) -> [String; 30] {
    [
        <crate::プロジェクト情報応答 as TS>::decl(設定),
        <crate::位置3次元 as TS>::decl(設定),
        <crate::チャンク座標 as TS>::decl(設定),
        <crate::世界の区画割り as TS>::decl(設定),
        <crate::散布の設定 as TS>::decl(設定),
        <crate::散布の個体 as TS>::decl(設定),
        <crate::マテリアル定義 as TS>::decl(設定),
        <crate::層割当 as TS>::decl(設定),
        <crate::マテリアル台帳 as TS>::decl(設定),
        <crate::大域世界構造 as TS>::decl(設定),
        <crate::地表材質層 as TS>::decl(設定),
        <crate::平面の位置 as TS>::decl(設定),
        <crate::等高線 as TS>::decl(設定),
        <crate::粗マスの塗り as TS>::decl(設定),
        <crate::見下ろし図の下書き as TS>::decl(設定),
        <crate::チャンク構造 as TS>::decl(設定),
        <crate::造成筆致Kind as TS>::decl(設定),
        <crate::造成筆致 as TS>::decl(設定),
        <crate::材質の筆致 as TS>::decl(設定),
        <crate::散布設定を変更する as TS>::decl(設定),
        <crate::急勾配を岩肌へベイクする as TS>::decl(設定),
        <crate::等高線を追加する as TS>::decl(設定),
        <crate::等高線を変更する as TS>::decl(設定),
        <crate::等高線を削除する as TS>::decl(設定),
        <crate::粗マスを塗る as TS>::decl(設定),
        <crate::等高線から高さ場を生成する as TS>::decl(設定),
        <crate::粗マスから地形を生成する as TS>::decl(設定),
        <crate::高さ場から等高線を導く as TS>::decl(設定),
        <crate::高さ場から粗マスを導く as TS>::decl(設定),
        <crate::編集コマンド as TS>::decl(設定),
    ]
}
