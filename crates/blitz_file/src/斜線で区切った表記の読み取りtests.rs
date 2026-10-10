//! 斜線で区切った表記の読み取りが、ルートの外へ出る表記と規則を破る成分を拒み、読んだ相対パスを絶対ディレクトリパスへ繋ぐと表記どおりの場所になることと、ディレクトリからの相対の求め方がその逆になることと、ディレクトリの下へ置き直すと親が先頭の成分になることを確かめる。
#![allow(clippy::unwrap_used)]

use crate::{ディレクトリ名, 名前の生成Error, 相対ディレクトリパス, 相対ファイルパス, 絶対ディレクトリパス};

fn ファイルの理由(表記: &str) -> Option<名前の生成Error> {
    相対ファイルパス::try_from斜線で区切った表記(表記).err()
}

#[test]
fn ファイルの表記は名前1つと入れ子の両方を読み表記どおりに表示する() {
    assert_eq!(相対ファイルパス::try_from斜線で区切った表記("catalog.blitzcatalog").unwrap().to_string(), "catalog.blitzcatalog");
    assert_eq!(相対ファイルパス::try_from斜線で区切った表記("textures/草/base.png").unwrap().to_string(), "textures/草/base.png");
}

#[test]
fn ファイルの表記はルートの外と絶対パスと逆斜線と空の成分を拒む() {
    assert_eq!(ファイルの理由("../a.bin"), Some(名前の生成Error::点が連なる));
    assert_eq!(ファイルの理由("/a.bin"), Some(名前の生成Error::空である));
    assert_eq!(ファイルの理由("a//b.bin"), Some(名前の生成Error::空である));
    assert_eq!(ファイルの理由("a\\b.bin"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ファイルの理由("C:/a.bin"), Some(名前の生成Error::区切り文字を含む));
    assert_eq!(ファイルの理由("a/"), Some(名前の生成Error::空である));
    assert_eq!(ファイルの理由(""), Some(名前の生成Error::空である));
}

#[test]
fn ディレクトリの表記は空を根として読み成分の破れを拒む() {
    assert_eq!(相対ディレクトリパス::try_from斜線で区切った表記("").unwrap(), 相対ディレクトリパス::根());
    assert_eq!(相対ディレクトリパス::try_from斜線で区切った表記("a/b").unwrap().to_string(), "a/b/");
    assert_eq!(相対ディレクトリパス::try_from斜線で区切った表記("a/../b").err(), Some(名前の生成Error::点が連なる));
}

#[test]
fn 読んだ表記を繋いだファイルからディレクトリからの相対を計算すると元の表記に戻る() {
    let ルート = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let 相対 = 相対ファイルパス::try_from斜線で区切った表記("世界/chunk_x0_z0.json").unwrap();
    let ファイル = ルート.相対ファイルパスを繋ぐ(&相対);
    assert_eq!(相対ファイルパス::calc基準からファイルへの相対(&ルート, &ファイル), Some(相対));
}

#[test]
fn 基準の下に無いファイルにはディレクトリからの相対が無い() {
    let ルート = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let ファイル = ルート.相対ファイルパスを繋ぐ(&相対ファイルパス::try_from斜線で区切った表記("甲/a.txt").unwrap());
    let 別のルート = ルート.相対ディレクトリパスを繋ぐ(&相対ディレクトリパス::try_from斜線で区切った表記("乙").unwrap());
    assert_eq!(相対ファイルパス::calc基準からファイルへの相対(&別のルート, &ファイル), None);
}

#[test]
fn 基準からディレクトリへの相対は基準そのものを根として返し外を拒む() {
    let ルート = 絶対ディレクトリパス::try_osの一時ディレクトリ().unwrap();
    let 相対 = 相対ディレクトリパス::try_from斜線で区切った表記("甲/乙").unwrap();
    let 子 = ルート.相対ディレクトリパスを繋ぐ(&相対);
    assert_eq!(相対ディレクトリパス::calc基準からディレクトリへの相対(&ルート, &子), Some(相対.clone()));
    assert_eq!(相対ディレクトリパス::calc基準からディレクトリへの相対(&ルート, &ルート), Some(相対ディレクトリパス::根()));
    assert_eq!(相対ディレクトリパス::calc基準からディレクトリへの相対(&子, &ルート), None);
}

#[test]
fn ディレクトリの下へ置き直すと親の名前が先頭の成分になる() {
    let 置き直した = 相対ファイルパス::try_from斜線で区切った表記("a/b.bin").unwrap().ディレクトリの下へ置き直す(ディレクトリ名::new("親"));
    assert_eq!(置き直した.to_string(), "親/a/b.bin");
    let 直下 = 相対ファイルパス::try_from斜線で区切った表記("c.bin").unwrap().ディレクトリの下へ置き直す(ディレクトリ名::new("親"));
    assert_eq!(直下.to_string(), "親/c.bin");
}
