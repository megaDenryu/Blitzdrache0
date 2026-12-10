//! 材質と画像の収集器: 使われた glTF の材質を、初めて使われた順に材質の材料にし、基本色の画像を初めて使われた順に画像の材料にして集める。

use std::collections::HashMap;

use blitz_model_editing_core::{材質の係数, 材質の名前, 画像の名前, 線形の色};
use gltf::{Image, Material, image::Source, material::AlphaMode};

use crate::{
    シーンの取り込みError, 取り込みの知らせ, 材質のreadError, 材質の捨てた欄Kind, 材質の材料, 材質の材料の番号, 画像のバイト列の解決器, 画像の材料, 画像の材料の番号, 知らせの収集器
};
use crate::{参照の種類, 取り込む基本色の画像, 書かれた参照};

/// 材質と画像の収集器とは、使われた glTF の材質と、基本色の画像を、初めて使われた順に集める可変の作業用の値のことである。同じ材質と同じ画像は、1つだけ足す。
pub(crate) struct 材質と画像の収集器<'a> {
    画像の解決器: 画像のバイト列の解決器<'a>,
    材質の番号map: HashMap<usize, 材質の材料の番号>,
    画像の番号map: HashMap<usize, 画像の材料の番号>,
    材質list: Vec<材質の材料>,
    画像list: Vec<画像の材料>,
}

impl<'a> 材質と画像の収集器<'a> {
    /// 画像のバイト列の解決器から、空の収集器を作る。
    pub(crate) fn from画像の解決器(画像の解決器: 画像のバイト列の解決器<'a>) -> Self {
        Self {
            画像の解決器,
            材質の番号map: HashMap::new(),
            画像の番号map: HashMap::new(),
            材質list: Vec::new(),
            画像list: Vec::new(),
        }
    }

    /// glTF の材質の材質の材料の番号を返す。初めて使われた材質なら、材質の材料にして足す。写せない欄は知らせる。係数が範囲の外なら断る。
    pub(crate) fn try_材質の番号を割り当てる(&mut self, 材質: &Material, 収集器: &mut 知らせの収集器) -> Result<Option<材質の材料の番号>, シーンの取り込みError> {
        let Some(gltfの番号) = 材質.index() else {
            return Ok(None);
        };
        if let Some(番号) = self.材質の番号map.get(&gltfの番号) {
            return Ok(Some(*番号));
        }
        let 名前 = 収集器.try_名前を作る(材質.name(), &format!("材質{gltfの番号}"), 材質の名前::try_from文字列)?;
        let 材質名 = 名前.文字列().to_owned();
        let 金属と粗さ = 材質.pbr_metallic_roughness();
        let 色の係数 = 金属と粗さ.base_color_factor();
        let 色の成分 = [色の係数[0], 色の係数[1], 色の係数[2]];
        let 基本色 = 線形の色::try_from成分(色の成分).map_err(|_| 範囲外のエラーを作る(&材質名, "基本色", 色の成分))?;
        let 粗さ = 材質の係数::try_from値(金属と粗さ.roughness_factor()).map_err(|_| 範囲外のエラーを作る(&材質名, "粗さ", [金属と粗さ.roughness_factor(); 3]))?;
        let 金属度 = 材質の係数::try_from値(金属と粗さ.metallic_factor()).map_err(|_| 範囲外のエラーを作る(&材質名, "金属度", [金属と粗さ.metallic_factor(); 3]))?;
        let 画像の番号 = match 取り込む基本色の画像(材質) {
            Some(画像) => Some(self.try_画像の番号を割り当てる(&画像, 収集器)?),
            None => None,
        };
        let 捨てた欄list = 捨てた欄を調べる(材質, 色の係数[3]);
        if !捨てた欄list.is_empty() {
            収集器.知らせを足す(取り込みの知らせ::材質の欄を捨てた { 材質名, 欄list: 捨てた欄list });
        }
        let 番号 = 材質の材料の番号::from添字(self.材質list.len());
        self.材質list.push(材質の材料::from名前と基本色と粗さと金属度(名前, 基本色, 粗さ, 金属度).with基本色の画像(画像の番号));
        self.材質の番号map.insert(gltfの番号, 番号);
        Ok(Some(番号))
    }

    /// 集めた材質の材料の列と、画像の材料の列にして返す。
    pub(crate) fn into列(self) -> (Vec<材質の材料>, Vec<画像の材料>) {
        (self.材質list, self.画像list)
    }

    fn try_画像の番号を割り当てる(&mut self, 画像: &Image, 収集器: &mut 知らせの収集器) -> Result<画像の材料の番号, シーンの取り込みError> {
        if let Some(番号) = self.画像の番号map.get(&画像.index()) {
            return Ok(*番号);
        }
        let 代わりの名前 = format!("画像{}", 画像.index());
        let 名前 = 収集器.try_名前を作る(画像.name().or_else(|| 参照先のファイル名(画像)), &代わりの名前, 画像の名前::try_from文字列)?;
        let バイト列 = self.画像の解決器.try_解決する(画像, 名前.文字列())?;
        let 番号 = 画像の材料の番号::from添字(self.画像list.len());
        self.画像list.push(画像の材料::from名前と符号化したバイト列(名前, バイト列));
        self.画像の番号map.insert(画像.index(), 番号);
        Ok(番号)
    }
}

// 係数が範囲の外であることを、材質の名前と欄の名前を添えた断る理由にする。成分のうち範囲の外の最初の値を添える。
fn 範囲外のエラーを作る(材質名: &str, 欄: &'static str, 成分list: [f32; 3]) -> 材質のreadError {
    let 値 = 成分list.into_iter().find(|成分| !(0.0..=1.0).contains(成分)).unwrap_or(f32::NAN);
    材質のreadError::係数が範囲の外 { 材質名: 材質名.to_owned(), 欄, 値 }
}

// エディターの材質に写せないので捨てる欄を、欄の種類の順に調べる。
fn 捨てた欄を調べる(材質: &Material, アルファ: f32) -> Vec<材質の捨てた欄Kind> {
    let 金属と粗さ = 材質.pbr_metallic_roughness();
    [
        (アルファ != 1.0, 材質の捨てた欄Kind::基本色のアルファ),
        (!matches!(材質.alpha_mode(), AlphaMode::Opaque), 材質の捨てた欄Kind::アルファの扱い),
        (金属と粗さ.metallic_roughness_texture().is_some(), 材質の捨てた欄Kind::金属度と粗さの画像),
        (材質.normal_texture().is_some(), 材質の捨てた欄Kind::法線の画像),
        (材質.occlusion_texture().is_some(), 材質の捨てた欄Kind::遮蔽の画像),
        (材質.emissive_factor() != [0.0; 3] || 材質.emissive_texture().is_some(), 材質の捨てた欄Kind::発光),
        (金属と粗さ.base_color_texture().is_some_and(|情報| 情報.tex_coord() != 0), 材質の捨てた欄Kind::別のUVを使う基本色の画像),
    ]
    .into_iter()
    .filter_map(|(捨てたか, 欄)| 捨てたか.then_some(欄))
    .collect()
}

// 画像が URI で外部のファイルを指すとき、URI のファイル名の部分。data: の URI と、ファイル名が空のものは None を返す。
fn 参照先のファイル名<'a>(画像: &Image<'a>) -> Option<&'a str> {
    match 画像.source() {
        Source::Uri { uri: 表記, .. } if 書かれた参照::from書かれた表記(表記).種類を判定する() != 参照の種類::データURI => 表記.rsplit('/').next().filter(|名前| !名前.is_empty()),
        _ => None,
    }
}
