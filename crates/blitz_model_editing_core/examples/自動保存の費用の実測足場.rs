//! 自動保存の費用の実測足場: 今の main の、コマンド1回の後の自動保存の費用を release で測る書き捨てのコード。測った結果を報告へ写したら消す。
//! 試料は分割数 (64, 64, 64) の箱(24,578頂点)に UV の層を足して6方向の投影を当てたモデルである。
//! (a) `to保存の内容` の時間、(b) そのバイト列を同じディレクトリの一時ファイルへ書いて改名する時間、(c) (a) と (b) の和を、初回1回と続けて15回測る。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md` の U0b。

use std::io::Write;
use std::path::Path;
use std::process::ExitCode;
use std::time::{Duration, Instant};

use blitz_editor_core::{保存できるファイル, 保存先, 履歴の上限の件数, 開いている編集ファイル, 開いている編集ファイルの識別子の発行元};
use blitz_model_editing_core::{UVの層, モデルCommand, モデルのファイル, 元の形の層, 操作の層の中身, 操作の層の添字, 箱の分割数, 箱の寸法, 箱の寸法Parameter};

type 実行の失敗 = Box<dyn std::error::Error>;

const 測る回数: usize = 15;

fn main() -> ExitCode {
    match 実行する() {
        Ok(()) => ExitCode::SUCCESS,
        Err(理由) => {
            println!("失敗: {理由}");
            ExitCode::FAILURE
        }
    }
}

fn 実行する() -> Result<(), 実行の失敗> {
    let フォルダー = std::env::temp_dir().join(format!("自動保存の費用の実測足場_{}", std::process::id()));
    std::fs::create_dir_all(&フォルダー)?;
    let 結果 = 測る(&フォルダー);
    std::fs::remove_dir_all(&フォルダー).ok();
    結果
}

fn 試料を作る() -> Result<モデルのファイル, 実行の失敗> {
    let 保存先 = 保存先::try_fromダイアログで選ばれたもの(std::env::temp_dir().join("自動保存の費用の実測足場の試料.blitzmodel"))?;
    let 上限 = 履歴の上限の件数::try_new(100)?;
    let mut 発行元 = 開いている編集ファイルの識別子の発行元::default();
    let mut 開いている = 開いている編集ファイル::<モデルのファイル>::新しいファイルを開く(モデルのファイル::default(), 保存先, 上限, &mut 発行元);
    let 分割数 = 箱の分割数::try_from数(64)?;
    let 材料 = 箱の寸法Parameter::default().with幅の分割数(分割数).with奥行きの分割数(分割数).with高さの分割数(分割数);
    開いている.try_applyコマンド(モデルCommand::元の形の層を変える { 元の形の層: 元の形の層::箱(箱の寸法::try_from材料(材料)?) })?;
    let 層 = 開いている.ファイル().次に足す層の識別子();
    let 添字 = 操作の層の添字::from添字(開いている.ファイル().積み重ね().操作の層list().len());
    開いている.try_applyコマンド(モデルCommand::層を足す { 添字, 層, 中身: 操作の層の中身::UVの層(UVの層::default()) })?;
    開いている.try_applyコマンド(モデルCommand::UVを投影する { 層 })?;
    Ok(開いている.ファイル().clone())
}

fn ミリ秒(時間: Duration) -> f64 {
    時間.as_secs_f64() * 1000.0
}

fn 要約を出す(見出し: &str, 初回: Duration, 続き: &mut [Duration]) {
    続き.sort();
    let 中央値 = 続き.get(続き.len() / 2).copied().unwrap_or_default();
    let 最小 = 続き.first().copied().unwrap_or_default();
    let 最大 = 続き.last().copied().unwrap_or_default();
    println!("[{見出し}] 中央値 {:.2} ms (最小 {:.2}, 最大 {:.2}) 初回 {:.2} ms", ミリ秒(中央値), ミリ秒(最小), ミリ秒(最大), ミリ秒(初回));
}

// 一時ファイルへ書いて改名する。製品の `一時ファイル経由の書き込み` と同じ手順を std で書く。
fn 一時ファイル経由で書く(保存先: &Path, 内容: &[u8]) -> std::io::Result<()> {
    let 一時 = 保存先.with_extension("blitzmodel.tmp");
    let mut ファイル = std::fs::OpenOptions::new().write(true).create_new(true).open(&一時)?;
    ファイル.write_all(内容)?;
    drop(ファイル);
    std::fs::rename(&一時, 保存先)
}

fn 測る(フォルダー: &Path) -> Result<(), 実行の失敗> {
    let ファイル = 試料を作る()?;
    let uvの面の角の数 = ファイル.計算したメッシュ().属性map().uvlist().map(<[_]>::len);
    println!("一番上の結果の UV の面の角の数: {uvの面の角の数:?}");
    if uvの面の角の数.is_none() {
        return Err("UV の属性が一番上の結果に載っていない".into());
    }
    let 保存先のパス = フォルダー.join("自動保存.blitzmodel");
    let mut a = Vec::new();
    let mut b = Vec::new();
    let mut c = Vec::new();
    let mut バイト数 = 0;
    for _ in 0..=測る回数 {
        let 始め = Instant::now();
        let 内容 = std::hint::black_box(ファイル.to保存の内容());
        let 中間 = Instant::now();
        一時ファイル経由で書く(&保存先のパス, 内容.バイト列())?;
        let 終わり = Instant::now();
        バイト数 = 内容.バイト列().len();
        a.push(中間 - 始め);
        b.push(終わり - 中間);
        c.push(終わり - 始め);
    }
    println!("保存の内容のバイト数: {バイト数}");
    for (見出し, mut 値list) in [("(a) to保存の内容", a), ("(b) ファイルへ書く", b), ("(c) 和", c)] {
        let 初回 = 値list.remove(0);
        要約を出す(見出し, 初回, &mut 値list);
    }
    Ok(())
}
