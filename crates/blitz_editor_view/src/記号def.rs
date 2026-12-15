//! 記号: 画面に出す意味を持つ記号の閉じた一覧。記号ごとに、意味の名前(ボタンの説明に出す文)と、記号の絵の SVG の本文を持つ。
//! 列挙と全部の選択肢の並び(`記号::全部`)と、意味の名前と絵の対応は、下の1つの宣言から作る。記号を足すときは宣言へ1行足す。カタログは `記号::全部` から並べる。
//! SVG の本文は `include_str!` でコードへ埋める。絵は Lucide のリリースから中身を変えずにコピーしたもので、このクレートのソースフォルダーの下のフォルダー `src/記号の絵` に置く(ライセンスの本文と版は同じフォルダーにある)。
//! 埋め込む元をクレートの中に置くのは、エディターがリポジトリを読まないことの検査(`cargo xtask conform`)が、クレートの外へ出る埋め込みと、文字列リテラルでない引数の埋め込みを違反にするためである。
//! 1行が1つの記号を宣言する宣言的なデータリテラルであり、行数で切ると一覧性が壊れるため、1ファイルに置く。
//! 画面の装飾の値(色・大きさ)は持たない。色は貼るときに文字の色で決まる。記号を操作の宣言・道具の名乗り・ゲームオブジェクトの種類へ結び付けることは、画面を置き換える作業が行う。
//! 参照: `_doc/設計/画面の部品の体系の実装の設計.md` の判断1・判断2・判断3。

use blitz_design::{MValueObject, M不変Data};
use sengen_egui::{アイコン, アイコンのボタン, ボタン型};

// 宣言の1行は「名前 => (意味の名前, 絵の本文)」である。絵の本文は、このファイルからの相対パスの文字列リテラルを1つだけ `include_str!` へ渡して書く。
macro_rules! 記号を宣言する {
    ($($名前:ident => ($意味の名前:literal, $絵の本文:expr)),+ $(,)?) => {
        /// 記号とは、画面に出す意味を持つ記号の絵と、その意味の名前の組を、閉じた一覧にしたもののことである。
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum 記号 {
            $(#[doc = $意味の名前] $名前),+
        }

        impl 記号 {
            /// 全部の記号。宣言の順に並ぶ。
            pub const 全部: &'static [記号] = &[$(記号::$名前),+];

            /// 記号の意味の名前。ボタンの説明に出す文である。
            pub const fn 意味の名前(self) -> &'static str {
                match self {
                    $(記号::$名前 => $意味の名前),+
                }
            }

            // 記号の絵の SVG の本文。
            const fn 絵の本文(self) -> &'static str {
                match self {
                    $(記号::$名前 => $絵の本文),+
                }
            }
        }
    };
}

記号を宣言する! {
    新しく作る => ("新しく作る", include_str!("記号の絵/file-plus.svg")),
    開く => ("開く", include_str!("記号の絵/folder-open.svg")),
    保存する => ("保存する", include_str!("記号の絵/save.svg")),
    取り消す => ("取り消す", include_str!("記号の絵/undo-2.svg")),
    やり直す => ("やり直す", include_str!("記号の絵/redo-2.svg")),
    再生する => ("再生する", include_str!("記号の絵/play.svg")),
    地面に沿わせる => ("地面に沿わせる", include_str!("記号の絵/land-plot.svg")),
    最終結果まで表示 => ("最終結果まで表示", include_str!("記号の絵/layers.svg")),
    ゲームオブジェクトを選ぶ => ("ゲームオブジェクトを選ぶ", include_str!("記号の絵/mouse-pointer-2.svg")),
    頂点を選ぶ => ("頂点を選ぶ", include_str!("記号の絵/circle-dot.svg")),
    辺を選ぶ => ("辺を選ぶ", include_str!("記号の絵/slash.svg")),
    面を選ぶ => ("面を選ぶ", include_str!("記号の絵/square.svg")),
    骨格を編集する => ("骨格を編集する", include_str!("記号の絵/waypoints.svg")),
    ウェイトを塗る => ("ウェイトを塗る", include_str!("記号の絵/droplet.svg")),
    シェイプキーを編集する => ("シェイプキーを編集する", include_str!("記号の絵/shapes.svg")),
    テクスチャを塗る => ("テクスチャを塗る", include_str!("記号の絵/brush.svg")),
    姿勢を付ける => ("姿勢を付ける", include_str!("記号の絵/person-arms-spread.svg")),
    造成 => ("造成", include_str!("記号の絵/shovel.svg")),
    地表ペイント => ("地表ペイント", include_str!("記号の絵/paintbrush.svg")),
    建物 => ("建物", include_str!("記号の絵/building.svg")),
    動物 => ("動物", include_str!("記号の絵/paw-print.svg")),
    道作成 => ("道作成", include_str!("記号の絵/route.svg")),
    道編集 => ("道編集", include_str!("記号の絵/pencil-ruler.svg")),
    等高線 => ("等高線", include_str!("記号の絵/waves-horizontal.svg")),
    粗マス => ("粗マス", include_str!("記号の絵/grid-3x3.svg")),
    タブを閉じる => ("タブを閉じる", include_str!("記号の絵/x.svg")),
    パネルのタブを足す => ("パネルのタブを足す", include_str!("記号の絵/plus.svg")),
    折り畳む => ("折り畳む", include_str!("記号の絵/chevron-down.svg")),
    展開する => ("展開する", include_str!("記号の絵/chevron-right.svg")),
    プレハブのインスタンス => ("プレハブのインスタンス", include_str!("記号の絵/link.svg")),
    整理用のゲームオブジェクト => ("整理用のゲームオブジェクト", include_str!("記号の絵/square-dashed.svg")),
    形を持つゲームオブジェクト => ("形を持つゲームオブジェクト", include_str!("記号の絵/box.svg")),
    形を持たないゲームオブジェクト => ("形を持たないゲームオブジェクト", include_str!("記号の絵/move-3d.svg")),
    並べ替えのつまみ => ("並べ替えのつまみ", include_str!("記号の絵/grip-vertical.svg")),
    差し込み先 => ("差し込み先", include_str!("記号の絵/arrow-up.svg")),
    子の無い行の印 => ("子の無い行", include_str!("記号の絵/dot.svg")),
    世界のファイル => ("世界のファイル", include_str!("記号の絵/earth.svg")),
    タイムラインのファイル => ("タイムラインのファイル", include_str!("記号の絵/film.svg")),
    プレハブのファイル => ("プレハブのファイル", include_str!("記号の絵/package.svg")),
    骨格のファイル => ("骨格のファイル", include_str!("記号の絵/bone.svg")),
    ブラウザで編集しているファイル => ("ブラウザで編集しているファイル", include_str!("記号の絵/app-window.svg")),
    フォルダー => ("フォルダー", include_str!("記号の絵/folder.svg")),
    分類に当たらないファイル => ("分類に当たらないファイル", include_str!("記号の絵/file.svg")),
}

impl M不変Data for 記号 {}
impl MValueObject for 記号 {}

impl 記号 {
    /// 記号の絵の SengenEgui のアイコン。色は持たず、貼るときに文字の色で塗られる。
    pub const fn アイコン(self) -> アイコン {
        アイコン::svgの本文から作る(self.絵の本文())
    }

    /// 記号のアイコンのボタン。説明に意味の名前が出る。役割を持たない記号のボタンである。
    pub fn ボタンを組む<変更>(self, 応答: 変更) -> ボタン型<変更> {
        アイコンのボタン(&self.アイコン(), self.意味の名前(), 応答)
    }
}
