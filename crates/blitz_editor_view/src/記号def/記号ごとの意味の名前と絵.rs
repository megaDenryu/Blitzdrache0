//! @purpose @contract @coupled @see 記号ごとの意味の名前と絵: 記号の列挙(`記号def.rs`)の選択肢ごとに、意味の名前と絵の SVG の本文を答える `impl 記号` を、1行1記号の表から組む。全部の選択肢の並び(`記号::全部`)も同じ表から作る。
//! 表の1行は、列挙の選択肢1つに当たる。マクロが組む `match self` は列挙の選択肢を全部受けるので、列挙にあって表に無い記号はコンパイルが落ちる。
//! 表を別のファイルに置くのは、記号を足す人が表だけを開けば済むためである。列挙を `記号def.rs` に直接書くのは、設計オントロジーの検査(`cargo xtask conform` の設計解釈マーカーの検査)がマクロの本体の中の `pub enum` を型の定義と見なさないためである。
//! 参照: `_doc/設計/画面の部品の体系の実装の設計.md` の判断1・判断2。

use super::記号;

// @contract 表の1行は「名前 => (意味の名前, 絵の本文)」である。絵の本文は、このファイルからの相対パスの文字列リテラルを1つだけ `include_str!` へ渡して書く。
macro_rules! 記号の表を組む {
    ($($名前:ident => ($意味の名前:literal, $絵の本文:expr)),+ $(,)?) => {
        impl 記号 {
            /// @explain 全部の記号。表の順に並ぶ。
            pub const 全部: &'static [記号] = &[$(記号::$名前),+];

            /// @explain 記号の意味の名前。ボタンの説明に出す文である。
            pub const fn 意味の名前(self) -> &'static str {
                match self {
                    $(記号::$名前 => $意味の名前),+
                }
            }

            // @explain 記号の絵の SVG の本文。
            pub(super) const fn 絵の本文(self) -> &'static str {
                match self {
                    $(記号::$名前 => $絵の本文),+
                }
            }
        }
    };
}

記号の表を組む! {
    新しく作る => ("新しく作る", include_str!("../記号の絵/file-plus.svg")),
    開く => ("開く", include_str!("../記号の絵/folder-open.svg")),
    保存する => ("保存する", include_str!("../記号の絵/save.svg")),
    取り消す => ("取り消す", include_str!("../記号の絵/undo-2.svg")),
    やり直す => ("やり直す", include_str!("../記号の絵/redo-2.svg")),
    再生する => ("再生する", include_str!("../記号の絵/play.svg")),
    地面に沿わせる => ("地面に沿わせる", include_str!("../記号の絵/land-plot.svg")),
    最終結果まで表示 => ("最終結果まで表示", include_str!("../記号の絵/layers.svg")),
    選択 => ("選択", include_str!("../記号の絵/mouse-pointer-2.svg")),
    ギズモで動かす => ("ギズモで動かす", include_str!("../記号の絵/move.svg")),
    ギズモで回す => ("ギズモで回す", include_str!("../記号の絵/rotate-3d.svg")),
    ギズモで大きさを変える => ("ギズモで大きさを変える", include_str!("../記号の絵/scale-3d.svg")),
    ゲームオブジェクトを選ぶ => ("ゲームオブジェクトを選ぶ", include_str!("../記号の絵/square-mouse-pointer.svg")),
    シーンのインスタンスを選ぶ => ("シーンのインスタンスを選ぶ", include_str!("../記号の絵/mouse-pointer-click.svg")),
    頂点を選ぶ => ("頂点を選ぶ", include_str!("../記号の絵/circle-dot.svg")),
    辺を選ぶ => ("辺を選ぶ", include_str!("../記号の絵/slash.svg")),
    面を選ぶ => ("面を選ぶ", include_str!("../記号の絵/square.svg")),
    骨格を編集する => ("骨格を編集する", include_str!("../記号の絵/waypoints.svg")),
    ウェイトを塗る => ("ウェイトを塗る", include_str!("../記号の絵/droplet.svg")),
    シェイプキーを編集する => ("シェイプキーを編集する", include_str!("../記号の絵/shapes.svg")),
    テクスチャを塗る => ("テクスチャを塗る", include_str!("../記号の絵/brush.svg")),
    姿勢を付ける => ("姿勢を付ける", include_str!("../記号の絵/person-arms-spread.svg")),
    造成 => ("造成", include_str!("../記号の絵/shovel.svg")),
    地表ペイント => ("地表ペイント", include_str!("../記号の絵/paintbrush.svg")),
    建物 => ("建物", include_str!("../記号の絵/building.svg")),
    動物 => ("動物", include_str!("../記号の絵/paw-print.svg")),
    道作成 => ("道作成", include_str!("../記号の絵/route.svg")),
    道編集 => ("道編集", include_str!("../記号の絵/pencil-ruler.svg")),
    等高線 => ("等高線", include_str!("../記号の絵/waves-horizontal.svg")),
    粗マス => ("粗マス", include_str!("../記号の絵/grid-3x3.svg")),
    タブを閉じる => ("タブを閉じる", include_str!("../記号の絵/x.svg")),
    パネルを閉じる => ("パネルを閉じる", include_str!("../記号の絵/x.svg")),
    パネルのタブを足す => ("パネルのタブを足す", include_str!("../記号の絵/plus.svg")),
    まとめたメニュー => ("入りきらないものを並べたメニュー", include_str!("../記号の絵/ellipsis.svg")),
    折り畳む => ("折り畳む", include_str!("../記号の絵/chevron-down.svg")),
    展開する => ("展開する", include_str!("../記号の絵/chevron-right.svg")),
    プレハブのインスタンス => ("プレハブのインスタンス", include_str!("../記号の絵/link.svg")),
    整理用のゲームオブジェクト => ("整理用のゲームオブジェクト", include_str!("../記号の絵/square-dashed.svg")),
    形を持つゲームオブジェクト => ("形を持つゲームオブジェクト", include_str!("../記号の絵/box.svg")),
    形を持たないゲームオブジェクト => ("形を持たないゲームオブジェクト", include_str!("../記号の絵/move-3d.svg")),
    並べ替えのつまみ => ("並べ替えのつまみ", include_str!("../記号の絵/grip-vertical.svg")),
    差し込み先 => ("差し込み先", include_str!("../記号の絵/arrow-up.svg")),
    子の無い行の印 => ("子の無い行", include_str!("../記号の絵/dot.svg")),
    世界のファイル => ("シーンのファイル", include_str!("../記号の絵/earth.svg")),
    タイムラインのファイル => ("タイムラインのファイル", include_str!("../記号の絵/film.svg")),
    プレハブのファイル => ("プレハブのファイル", include_str!("../記号の絵/package.svg")),
    骨格のファイル => ("骨格のファイル", include_str!("../記号の絵/bone.svg")),
    ブラウザで編集しているファイル => ("ブラウザで編集しているファイル", include_str!("../記号の絵/app-window.svg")),
    フォルダー => ("フォルダー", include_str!("../記号の絵/folder.svg")),
    分類に当たらないファイル => ("分類に当たらないファイル", include_str!("../記号の絵/file.svg")),
    開いているファイル => ("開いているファイル", include_str!("../記号の絵/file-pen-line.svg")),
    人物定義のファイル => ("人物定義のファイル", include_str!("../記号の絵/file-user.svg")),
    仕様編集のファイル => ("仕様編集のファイル", include_str!("../記号の絵/clipboard-list.svg")),
    物語編集のファイル => ("物語編集のファイル", include_str!("../記号の絵/book-open-text.svg")),
    画像のファイル => ("画像のファイル", include_str!("../記号の絵/file-image.svg")),
    動画のファイル => ("動画のファイル", include_str!("../記号の絵/file-video-camera.svg")),
    音のファイル => ("音のファイル", include_str!("../記号の絵/file-music.svg")),
    モデルのファイル => ("モデルのファイル", include_str!("../記号の絵/file-box.svg")),
    地形のファイル => ("地形のファイル", include_str!("../記号の絵/mountain.svg")),
    フォントのファイル => ("フォントのファイル", include_str!("../記号の絵/file-type.svg")),
}
