//! 場面 A・B・C を公開コマンドで組み、コアの時間と UV の検査値を測る足場。

use std::hint::black_box;
use std::time::{Duration, Instant};

use blitz_design::MEntity;
use blitz_editor_core::{保存先, 履歴の上限の件数, 開いている編集ファイル, 開いている編集ファイルの識別子の発行元};
use blitz_math::{ローカル, メートル, 位置, 変位};

use crate::{
    UVの層, シェイプキーの名前, シェイプキーの層, シェイプキーの強さ, シェイプキーの強さを変える事前計算, スキンウェイトの塗り方, スキンの層, スキンの重み, モデルCommand, モデルのUVCommand,
    モデルのシェイプキーCommand, モデルのスキンウェイトCommand, モデルのファイル, 位相つきのメッシュ, 元の形の層, 層の中のシェイプキー, 層の状態, 層の計算の結果,
    層の識別子, 手作業の箱, 押し出しの設定, 操作の層の中身, 操作の層の添字, 箱の分割数, 箱の寸法, 箱の寸法Parameter, 箱へ足す操作, 選んだ要素, 属性の層, 面の角のUV,
    頂点ごとの塗る量, 頂点の変位, 頂点の変位List, 頂点の識別子, 骨の識別子, 骨の配置,
};

pub(super) type 計測Error = Box<dyn std::error::Error>;
pub(super) type 開いたモデル = 開いている編集ファイル<モデルのファイル>;
pub(super) const フレーム数: u16 = 31;

pub(super) struct 強さの場面 {
    pub(super) モデル: 開いたモデル,
    pub(super) 箱: 層の識別子,
    pub(super) キー: 層の中のシェイプキー,
    pub(super) 投影: 層の識別子,
}

pub(super) struct 一筆の場面 {
    pub(super) モデル: 開いたモデル,
    pub(super) 投影: 層の識別子,
    スキン: 層の識別子,
    骨: 骨の識別子,
    塗る頂点list: Vec<頂点の識別子>,
}

#[test]
#[ignore]
fn モデル編集の実測足場_強さ() -> Result<(), 計測Error> {
    let 場面 = 強さの場面::組む()?;
    let 事前計算 = 場面.事前計算を測る()?;
    let 強さlist = (0..=フレーム数).map(測る強さ).collect::<Result<Vec<_>, _>>()?;
    let 控え = 層のメッシュ(&場面.モデル, 場面.投影)?;
    フレームを測る("場面A", 控え, |番号| Ok(事前計算.calc仮に強さを変えた結果(強さlist[usize::from(番号)])))
}

#[test]
#[ignore]
fn モデル編集の実測足場_一筆() -> Result<(), 計測Error> {
    let 場面 = 一筆の場面::組む()?;
    let コマンドlist = (0..=フレーム数).map(|番号| 場面.塗るコマンド(番号)).collect::<Result<Vec<_>, _>>()?;
    let 控え = 層のメッシュ(&場面.モデル, 場面.投影)?;
    フレームを測る("場面B", 控え, |番号| 場面.仮に塗る(&コマンドlist[usize::from(番号)], 場面.投影))
}

#[test]
#[ignore]
fn モデル編集の実測足場_頂点の移動を確定() -> Result<(), 計測Error> {
    let mut 場面 = 強さの場面::組む()?;
    let 変位 = 動かす頂点の変位(層のメッシュ(&場面.モデル, 場面.箱)?)?;
    let コマンド = モデルCommand::箱へ操作を足す { 箱: 場面.箱, 操作: 箱へ足す操作::頂点を動かす(変位) };
    let 始め = Instant::now();
    場面.モデル.try_applyコマンド(コマンド)?;
    println!("場面C 確定1回 {:.3} ms", ミリ秒(始め.elapsed()));
    let 結果 = 層のメッシュ(&場面.モデル, 場面.投影)?;
    形の大きさを出す("場面C", 結果);
    println!("場面C UVの検査値 {:016x}", uvの検査値(結果)?);
    Ok(())
}

impl 強さの場面 {
    pub(super) fn 組む() -> Result<Self, 計測Error> {
        let mut モデル = 分割した箱を開く()?;
        let 箱 = 空の箱を足す(&mut モデル)?;
        let シェイプキーの層 = シェイプキーの層::default();
        let キーの識別子 = シェイプキーの層.次に足すシェイプキーの識別子();
        let 層 = 一番上へ層を足す(&mut モデル, 操作の層の中身::属性の層(属性の層::シェイプキー(シェイプキーの層)))?;
        let 投影 = 投影した層を足す(&mut モデル)?;
        上の中央を押し出す(&mut モデル, 箱)?;
        let キー = 層の中のシェイプキー::from層とシェイプキー(層, キーの識別子);
        let 名前 = シェイプキーの名前::try_from文字列("箱の上を動かす")?;
        モデル.try_applyコマンド(モデルCommand::シェイプキー(モデルのシェイプキーCommand::シェイプキーを足す { シェイプキー: キー, 名前 }))?;
        let 変位 = 動かす頂点の変位(層のメッシュ(&モデル, 箱)?)?;
        モデル.try_applyコマンド(モデルCommand::シェイプキー(モデルのシェイプキーCommand::シェイプキーの頂点を動かす { シェイプキー: キー, 変位 }))?;
        Ok(Self { モデル, 箱, キー, 投影 })
    }

    pub(super) fn 事前計算を測る(&self) -> Result<シェイプキーの強さを変える事前計算, 計測Error> {
        let 始め = Instant::now();
        let 事前計算 = シェイプキーの強さを変える事前計算::try_fromモデルのファイル(self.モデル.ファイル(), self.キー)?;
        println!("場面A つかんだときの事前計算 {:.3} ms", ミリ秒(始め.elapsed()));
        Ok(事前計算)
    }
}

impl 一筆の場面 {
    pub(super) fn 組む() -> Result<Self, 計測Error> {
        let mut モデル = 分割した箱を開く()?;
        let 根 = 骨を足す(&mut モデル, None, -0.5, -0.2)?;
        let 中 = 骨を足す(&mut モデル, Some(根), -0.2, 0.1)?;
        let 骨 = 骨を足す(&mut モデル, Some(中), 0.1, 0.5)?;
        let 箱 = 空の箱を足す(&mut モデル)?;
        let スキン = 一番上へ層を足す(&mut モデル, 操作の層の中身::属性の層(属性の層::スキン(スキンの層::default())))?;
        let 投影 = 投影した層を足す(&mut モデル)?;
        上の中央を押し出す(&mut モデル, 箱)?;
        モデル.try_applyコマンド(モデルCommand::スキンウェイト(モデルのスキンウェイトCommand::スキンウェイトを自動で付ける { 層: スキン }))?;
        let 塗る頂点list: Vec<_> = 層のメッシュ(&モデル, スキン)?
            .頂点list().iter().filter(|頂点| 頂点.位置().y().値() < -0.3).take(500).map(|頂点| 頂点.識別子().clone()).collect();
        assert_eq!(塗る頂点list.len(), 500);
        Ok(Self { モデル, 投影, スキン, 骨, 塗る頂点list })
    }

    pub(super) fn 塗るコマンド(&self, 番号: u16) -> Result<モデルCommand, 計測Error> {
        let 重み = スキンの重み::try_from実数(0.2 + 0.01 * f32::from(番号))?;
        let 量 = 頂点ごとの塗る量::try_from組list(self.塗る頂点list.iter().map(|頂点| (頂点.clone(), 重み)).collect())?;
        Ok(モデルCommand::スキンウェイト(モデルのスキンウェイトCommand::スキンウェイトを塗る {
            層: self.スキン, 骨: self.骨, 塗り方: スキンウェイトの塗り方::塗り足す, 量,
        }))
    }

    pub(super) fn 仮に塗る(&self, コマンド: &モデルCommand, 一番上: 層の識別子) -> Result<層の計算の結果, 計測Error> {
        Ok(self.モデル.ファイル().try_calcコマンドを仮に当てた層の結果(コマンド, 一番上)?)
    }
}

pub(super) fn 測る強さ(番号: u16) -> Result<シェイプキーの強さ, 計測Error> {
    Ok(シェイプキーの強さ::try_from値(f32::from(番号 + 1) / f32::from(フレーム数 + 1))?)
}

fn 分割した箱を開く() -> Result<開いたモデル, 計測Error> {
    let 保存先 = 保存先::try_fromダイアログで選ばれたもの(std::env::temp_dir().join("P2_U1の計測足場.blitzmodel"))?;
    let 上限 = 履歴の上限の件数::try_new(32)?;
    let mut 発行元 = 開いている編集ファイルの識別子の発行元::default();
    let mut モデル = 開いたモデル::新しいファイルを開く(モデルのファイル::default(), 保存先, 上限, &mut 発行元);
    let 分割数 = 箱の分割数::try_from数(64)?;
    let 材料 = 箱の寸法Parameter::default().with幅の分割数(分割数).with奥行きの分割数(分割数).with高さの分割数(分割数);
    モデル.try_applyコマンド(モデルCommand::元の形の層を変える { 元の形の層: 元の形の層::箱(箱の寸法::try_from材料(材料)?) })?;
    let メッシュ = 層のメッシュ(&モデル, 元の形の層::識別子)?;
    assert_eq!(メッシュ.頂点list().len(), 24_578);
    形の大きさを出す("元の形の層", メッシュ);
    Ok(モデル)
}

fn 一番上へ層を足す(モデル: &mut 開いたモデル, 中身: 操作の層の中身) -> Result<層の識別子, 計測Error> {
    let ファイル = モデル.ファイル();
    let 層 = ファイル.次に足す層の識別子();
    let 添字 = 操作の層の添字::from添字(ファイル.積み重ね().操作の層list().len());
    モデル.try_applyコマンド(モデルCommand::層を足す { 添字, 層, 中身 })?;
    Ok(層)
}

pub(super) fn 空の箱を足す(モデル: &mut 開いたモデル) -> Result<層の識別子, 計測Error> {
    一番上へ層を足す(モデル, 操作の層の中身::手作業の箱(手作業の箱::default()))
}

fn 投影した層を足す(モデル: &mut 開いたモデル) -> Result<層の識別子, 計測Error> {
    let 層 = 一番上へ層を足す(モデル, 操作の層の中身::UVの層(UVの層::default()))?;
    モデル.try_applyコマンド(モデルCommand::UV(モデルのUVCommand::UVを投影する { 層 }))?;
    uvの検査値(層のメッシュ(モデル, 層)?)?;
    Ok(層)
}

fn 上の中央を押し出す(モデル: &mut 開いたモデル, 箱: 層の識別子) -> Result<(), 計測Error> {
    押し出しを足す(モデル, 箱, 元の形の層::識別子, 64, |角| {
        (角.y().値() - 0.5).abs() < 0.0001 && 角.x().値().abs() <= 0.0626 && 角.z().値().abs() <= 0.0626
    })
}

pub(super) fn 押し出しを足す(モデル: &mut 開いたモデル, 箱: 層の識別子, 入力: 層の識別子, 面の数: usize, 角を含むか: impl Fn(位置<ローカル>) -> bool) -> Result<(), 計測Error> {
    let メッシュ = 層のメッシュ(モデル, 入力)?;
    let 面set: std::collections::BTreeSet<_> = メッシュ.面list().iter()
        .filter(|面| 面.角list().iter().all(|角| 角を含むか(メッシュ.頂点(*角).位置())))
        .map(|面| 面.識別子().clone()).collect();
    assert_eq!(面set.len(), 面の数);
    let 前の頂点数 = メッシュ.頂点list().len();
    let 選ぶ = 箱へ足す操作::選ぶ(選んだ要素::面(面set));
    モデル.try_applyコマンド(モデルCommand::箱へ操作を足す { 箱, 操作: 選ぶ })?;
    let 設定 = 押し出しの設定::try_from距離(メートル::new(0.05))?;
    モデル.try_applyコマンド(モデルCommand::箱へ操作を足す { 箱, 操作: 箱へ足す操作::押し出す(設定) })?;
    let 結果 = 層のメッシュ(モデル, 箱)?;
    assert!(結果.頂点list().len() > 前の頂点数);
    Ok(())
}

fn 動かす頂点の変位(メッシュ: &位相つきのメッシュ) -> Result<頂点の変位List, 計測Error> {
    let 動かす量 = 変位::<ローカル>::from成分(メートル::new(0.01), メートル::new(0.02), メートル::new(0.0));
    let 頂点list: Vec<_> = メッシュ.頂点list().iter().filter(|頂点| {
        let 位置 = 頂点.位置();
        位置.y().値() >= 0.499 && 位置.x().値().abs() <= 0.125 && 位置.z().値().abs() <= 0.125
    }).take(100).map(|頂点| 頂点の変位::from頂点と変位(頂点.識別子().clone(), 動かす量)).collect();
    assert_eq!(頂点list.len(), 100);
    Ok(頂点の変位List::try_from頂点の変位list(頂点list)?)
}

fn 骨を足す(モデル: &mut 開いたモデル, 親: Option<骨の識別子>, 根の高さ: f32, 先の高さ: f32) -> Result<骨の識別子, 計測Error> {
    let 骨 = モデル.ファイル().モデルの骨格().次に発行する骨の識別子();
    let 根 = 位置::<ローカル>::new(メートル::new(0.0), メートル::new(根の高さ), メートル::new(0.0));
    let 先 = 位置::<ローカル>::new(メートル::new(0.0), メートル::new(先の高さ), メートル::new(0.0));
    モデル.try_applyコマンド(モデルCommand::骨を足す { 骨, 親, 配置: 骨の配置::try_from根と先(根, 先)? })?;
    Ok(骨)
}

pub(super) fn 層のメッシュ(モデル: &開いたモデル, 層: 層の識別子) -> Result<&位相つきのメッシュ, 計測Error> {
    let 結果 = モデル.ファイル().層の計算の結果(層).ok_or("指定した層の結果が無い")?;
    assert_ne!(結果.状態(), 層の状態::大きさが上限を超えた);
    Ok(結果.メッシュ())
}

fn フレームを測る(名前: &str, 控え: &位相つきのメッシュ, mut 計算: impl FnMut(u16) -> Result<層の計算の結果, 計測Error>) -> Result<(), 計測Error> {
    形の大きさを出す(名前, 控え);
    drop(black_box(計算(0)?));
    let mut 時間list = Vec::with_capacity(usize::from(フレーム数));
    for 番号 in 1..=フレーム数 {
        let 始め = Instant::now();
        let 結果 = black_box(計算(番号)?);
        時間list.push(始め.elapsed());
        フレームの結果を出す(名前, 番号, 控え, &結果)?;
    }
    時間list.sort_unstable();
    println!("{名前} {フレーム数}フレーム 中央値 {:.3} ms 最大 {:.3} ms", ミリ秒(時間list[時間list.len() / 2]), ミリ秒(時間list[時間list.len() - 1]));
    Ok(())
}

fn フレームの結果を出す(名前: &str, 番号: u16, 控え: &位相つきのメッシュ, 結果: &層の計算の結果) -> Result<(), 計測Error> {
    assert_ne!(結果.状態(), 層の状態::大きさが上限を超えた);
    let メッシュ = 結果.メッシュ();
    let 動いた数 = 位置が変わった頂点の数(控え, メッシュ);
    let 検査値 = uvの検査値(メッシュ)?;
    println!("{名前} フレーム {番号:02} 位置が変わった頂点 {動いた数} UVの検査値 {検査値:016x} 層の状態 {:?}", 結果.状態());
    Ok(())
}

fn 位置が変わった頂点の数(控え: &位相つきのメッシュ, 今: &位相つきのメッシュ) -> usize {
    assert_eq!(控え.頂点list().len(), 今.頂点list().len());
    控え.頂点list().iter().zip(今.頂点list()).filter(|(前, 今)| {
        assert_eq!(前.識別子(), 今.識別子());
        前.位置() != 今.位置()
    }).count()
}

fn uvの検査値(メッシュ: &位相つきのメッシュ) -> Result<u64, 計測Error> {
    let uvlist = メッシュ.属性map().uvlist().ok_or("結果に UV の属性が無い")?;
    assert_eq!(uvlist.len(), 面の角の数(メッシュ));
    // FNV-1a。各角の設定の有無に続いて、設定された u と v のビットをリトルエンディアンで加える。
    let mut ハッシュ = 0xcbf2_9ce4_8422_2325_u64;
    let mut 加える = |バイト| ハッシュ = (ハッシュ ^ u64::from(バイト)).wrapping_mul(0x0000_0100_0000_01b3);
    for uv in uvlist {
        match uv {
            面の角のUV::未設定 => 加える(0_u8),
            面の角のUV::置いた(位置) => {
                加える(1);
                for バイト in 位置.u().to_bits().to_le_bytes().into_iter().chain(位置.v().to_bits().to_le_bytes()) {
                    加える(バイト);
                }
            }
        }
    }
    Ok(ハッシュ)
}

fn 面の角の数(メッシュ: &位相つきのメッシュ) -> usize {
    メッシュ.面list().iter().map(|面| 面.角list().len()).sum()
}

pub(super) fn 形の大きさを出す(名前: &str, メッシュ: &位相つきのメッシュ) {
    println!("{名前} 頂点 {} 面 {} 面の角 {}", メッシュ.頂点list().len(), メッシュ.面list().len(), 面の角の数(メッシュ));
}

pub(super) fn ミリ秒(時間: Duration) -> f64 {
    時間.as_secs_f64() * 1000.0
}
