// 書き捨て(足場)。ミュシャ風の装飾の JS(Google ドライブのモック)と Rust の移植先を、座標で比べる。
// 使い方:
//   node 座標の比べ足場.mjs 出力 <JSの出力先フォルダー>
//   node 座標の比べ足場.mjs 照合 <Rustの出力フォルダー> <JSの出力フォルダー> [結果の出力先フォルダー]
// JS の側は、モックの JS を vm で読み込み、Canvas の ctx の代わりに、呼ばれた操作を記録する偽の ctx を渡す。
// 記録の形は Rust の example(座標の比べ足場.rs)が出す JSON と同じにする。決まりは、この冒頭の説明と下の記録の関数にある。
// 許す差は 1e-6。比べるのは、場面(茎の曲線と器官の姿)・器官の絵(描く操作の列)・飾りの形(外の線と内の線)の3つ。

import fs from "node:fs";
import path from "node:path";
import vm from "node:vm";

const 共有のフォルダー = "G:/マイドライブ/ArtNouveau共有";
const 最終モックのフォルダー = "G:/マイドライブ/ArtNouveauFinalMock";
const 許す差 = 1e-6;
const 基準の長さ = 100;
const 場面の出力名 = "場面.json";
const 器官の出力名 = "器官.json";
const 形の出力名 = "形.json";

// ---------------------------------------------------------------- 色と記録の形

function 色にする(文字列) {
  const 空白なし = String(文字列).trim();
  let 一致 = /^#([0-9a-f]{6})$/i.exec(空白なし);
  if (一致) {
    const 値 = parseInt(一致[1], 16);
    return [(値 >> 16) & 255, (値 >> 8) & 255, 値 & 255, 1];
  }
  一致 = /^#([0-9a-f])([0-9a-f])([0-9a-f])$/i.exec(空白なし);
  if (一致) return [parseInt(一致[1] + 一致[1], 16), parseInt(一致[2] + 一致[2], 16), parseInt(一致[3] + 一致[3], 16), 1];
  一致 = /^rgba?\(([^)]*)\)$/i.exec(空白なし);
  if (一致) {
    const 成分List = 一致[1].split(",").map((成分) => Number(成分.trim()));
    if (成分List.slice(0, 3).some((成分) => !Number.isInteger(成分))) throw new Error(`整数でない色の成分: ${文字列}`);
    return [成分List[0], 成分List[1], 成分List[2], 成分List.length > 3 ? 成分List[3] : 1];
  }
  throw new Error(`読めない色: ${文字列}`);
}

class 偽の色の傾き {
  constructor(内容) {
    this.内容 = 内容;
    this.止まりList = [];
  }

  addColorStop(位置, 色の文字列) {
    // Rust の 色の止まりList と同じく、同じ位置の止まりは後から足したものを後ろに置く。
    let 足す所 = 0;
    while (足す所 < this.止まりList.length && this.止まりList[足す所][0] <= 位置) 足す所++;
    this.止まりList.splice(足す所, 0, [位置, 色にする(色の文字列)]);
  }

  to記録() {
    return { ...this.内容, 止まり: this.止まりList.map(([位置, 色]) => [位置, [...色]]) };
  }
}

function 塗りの記録にする(値) {
  if (値 instanceof 偽の色の傾き) return 値.to記録();
  return { 種類: "単色", 色: 色にする(値) };
}

const 単位の行列 = [1, 0, 0, 1, 0, 0];

function 行列で写す(行列, x, y) {
  const [a, b, c, d, e, f] = 行列;
  return [e + (a * x + c * y), f + (b * x + d * y)];
}

function 周の点(弧, 媒介変数の角) {
  const 正弦 = Math.sin(媒介変数の角);
  const 余弦 = Math.cos(媒介変数の角);
  const 回転の正弦 = Math.sin(弧.回転);
  const 回転の余弦 = Math.cos(弧.回転);
  const 横 = 弧.半径[0] * 余弦;
  const 縦 = 弧.半径[1] * 正弦;
  const 回した = [回転の余弦 * 横 - 回転の正弦 * 縦, 回転の正弦 * 横 + 回転の余弦 * 縦];
  return 行列で写す(弧.行列, 弧.中心[0] + 回した[0], 弧.中心[1] + 回した[1]);
}

// Canvas の ctx の代わりに、呼ばれた操作を Rust の描く操作の列と同じ形で記録する。
class 記録するCtx {
  constructor() {
    this.状態 = {
      行列: [...単位の行列],
      塗り: { 種類: "単色", 色: [0, 0, 0, 1] },
      線: { 種類: "単色", 色: [0, 0, 0, 1] },
      太さ: 1,
      端: "平ら",
      継ぎ目: "マイター",
      不透明度: 1,
      切り抜き: []
    };
    this.積んだ状態List = [];
    this.経路を空にする();
    this.操作List = [];
  }

  経路を空にする() {
    this.済んだ部分経路List = [];
    this.今の始点 = null;
    this.今の区間List = [];
  }

  今の部分経路を済ませる(閉じるか) {
    const 区間List = this.今の区間List;
    const 始点 = this.今の始点;
    this.今の区間List = [];
    this.今の始点 = null;
    if (始点 !== null && 区間List.length > 0) this.済んだ部分経路List.push({ 始点, 閉じる: 閉じるか, 区間: 区間List });
  }

  部分経路を始める(点) {
    this.今の部分経路を済ませる(false);
    this.今の始点 = 点;
  }

  今の点() {
    if (this.今の始点 === null) return null;
    const 最後 = this.今の区間List[this.今の区間List.length - 1];
    if (最後 === undefined) return this.今の始点;
    if (最後.種類 === "弧") return 周の点(最後, 最後.始め + 最後.回る角);
    return 最後.終点;
  }

  固めた経路() {
    const 経路 = [...this.済んだ部分経路List];
    if (this.今の始点 !== null && this.今の区間List.length > 0) 経路.push({ 始点: this.今の始点, 閉じる: false, 区間: [...this.今の区間List] });
    return 経路;
  }

  // 経路
  beginPath() {
    this.経路を空にする();
  }

  moveTo(x, y) {
    this.部分経路を始める(行列で写す(this.状態.行列, x, y));
  }

  lineTo(x, y) {
    const 終点 = 行列で写す(this.状態.行列, x, y);
    if (this.今の始点 === null) {
      this.部分経路を始める(終点);
      return;
    }
    this.今の区間List.push({ 種類: "直線", 終点 });
  }

  quadraticCurveTo(cx, cy, x, y) {
    const 制御点 = 行列で写す(this.状態.行列, cx, cy);
    const 終点 = 行列で写す(this.状態.行列, x, y);
    if (this.今の始点 === null) this.部分経路を始める(制御点);
    this.今の区間List.push({ 種類: "二次", 制御点, 終点 });
  }

  bezierCurveTo(c1x, c1y, c2x, c2y, x, y) {
    const 制御点1 = 行列で写す(this.状態.行列, c1x, c1y);
    const 制御点2 = 行列で写す(this.状態.行列, c2x, c2y);
    const 終点 = 行列で写す(this.状態.行列, x, y);
    if (this.今の始点 === null) this.部分経路を始める(制御点1);
    this.今の区間List.push({ 種類: "三次", 制御点1, 制御点2, 終点 });
  }

  arc(x, y, 半径, 始めの角, 終わりの角, 反時計回り = false) {
    if (反時計回り) throw new Error("反時計回りの弧は Rust の側が持たない");
    this.ellipse(x, y, 半径, 半径, 0, 始めの角, 終わりの角, false);
  }

  ellipse(x, y, 横の半径, 縦の半径, 回転, 始めの角, 終わりの角, 反時計回り = false) {
    if (反時計回り) throw new Error("反時計回りの弧は Rust の側が持たない");
    const 差 = 終わりの角 - 始めの角;
    const 周 = Math.PI * 2;
    let 回る角;
    if (差 >= 周) 回る角 = 周;
    else {
      回る角 = 差 % 周;
      if (回る角 < 0) 回る角 += 周;
    }
    const 弧 = { 種類: "弧", 行列: [...this.状態.行列], 中心: [x, y], 半径: [横の半径, 縦の半径], 回転, 始め: 始めの角, 回る角 };
    const 始点 = 周の点(弧, 始めの角);
    const 今の点 = this.今の点();
    if (今の点 === null) this.部分経路を始める(始点);
    else if (今の点[0] !== 始点[0] || 今の点[1] !== 始点[1]) this.今の区間List.push({ 種類: "直線", 終点: 始点 });
    this.今の区間List.push(弧);
  }

  closePath() {
    const 始点 = this.今の始点;
    if (始点 === null) return;
    this.今の部分経路を済ませる(true);
    this.今の始点 = 始点;
  }

  // 描く
  fill() {
    const 経路 = this.固めた経路();
    if (経路.length === 0) return;
    this.操作List.push({
      操作: "塗る",
      経路,
      色: this.状態.塗り,
      行列: [...this.状態.行列],
      不透明度: this.状態.不透明度,
      切り抜き: [...this.状態.切り抜き]
    });
  }

  stroke() {
    const 経路 = this.固めた経路();
    if (経路.length === 0) return;
    this.操作List.push({
      操作: "線",
      経路,
      色: this.状態.線,
      太さ: this.状態.太さ,
      端: this.状態.端,
      継ぎ目: this.状態.継ぎ目,
      行列: [...this.状態.行列],
      不透明度: this.状態.不透明度,
      切り抜き: [...this.状態.切り抜き]
    });
  }

  clip() {
    const 経路 = this.固めた経路();
    if (経路.length !== 1) throw new Error(`切り抜きの経路の部分経路が${経路.length}個`);
    this.状態.切り抜き.push(経路[0]);
  }

  // 状態と変換
  save() {
    this.積んだ状態List.push({ ...this.状態, 行列: [...this.状態.行列], 切り抜き: [...this.状態.切り抜き] });
  }

  restore() {
    const 積んだ状態 = this.積んだ状態List.pop();
    if (積んだ状態 !== undefined) this.状態 = 積んだ状態;
  }

  translate(x, y) {
    const [a, b, c, d, e, f] = this.状態.行列;
    this.状態.行列 = [a, b, c, d, e + (a * x + c * y), f + (b * x + d * y)];
  }

  rotate(角) {
    const 正弦 = Math.sin(角);
    const 余弦 = Math.cos(角);
    const [a, b, c, d, e, f] = this.状態.行列;
    this.状態.行列 = [a * 余弦 + c * 正弦, b * 余弦 + d * 正弦, a * -正弦 + c * 余弦, b * -正弦 + d * 余弦, e, f];
  }

  scale(横, 縦) {
    const [a, b, c, d, e, f] = this.状態.行列;
    this.状態.行列 = [a * 横, b * 横, c * 縦, d * 縦, e, f];
  }

  createLinearGradient(x0, y0, x1, y1) {
    return new 偽の色の傾き({ 種類: "線形", 始点: [x0, y0], 終点: [x1, y1] });
  }

  createRadialGradient(x0, y0, r0, x1, y1, r1) {
    return new 偽の色の傾き({ 種類: "放射", 始めの円: [x0, y0, r0], 終わりの円: [x1, y1, r1] });
  }

  set fillStyle(値) {
    this.状態.塗り = 塗りの記録にする(値);
  }

  set strokeStyle(値) {
    this.状態.線 = 塗りの記録にする(値);
  }

  set lineWidth(値) {
    if (Number.isFinite(値) && 値 > 0) this.状態.太さ = 値;
  }

  set lineCap(値) {
    if (値 === "butt") this.状態.端 = "平ら";
    else if (値 === "round") this.状態.端 = "丸";
    else throw new Error(`Rust の側が持たない端: ${値}`);
  }

  set lineJoin(値) {
    if (値 === "miter") this.状態.継ぎ目 = "マイター";
    else if (値 === "round") this.状態.継ぎ目 = "丸";
    else throw new Error(`Rust の側が持たない継ぎ目: ${値}`);
  }

  set globalAlpha(値) {
    if (値 >= 0 && 値 <= 1) this.状態.不透明度 = 値;
  }

  get globalAlpha() {
    return this.状態.不透明度;
  }
}

// ---------------------------------------------------------------- モックの JS の読み込み

function モックを読み込む() {
  const 文脈 = vm.createContext({ console });
  const 読む = (フォルダー, ファイル) => {
    const 場所 = path.join(フォルダー, ファイル);
    vm.runInContext(fs.readFileSync(場所, "utf8"), 文脈, { filename: 場所 });
  };
  const 植物 = path.join(共有のフォルダー, "植物");
  for (const ファイル of ["色.js", "補間と乱数.js", "三次曲線.js", "インクの縁取り.js", "器官の絵の表.js", "植物の定義.js", "茎の絵.js", "場面で使う絵.js", "配置した茎.js", "配置した場面.js"]) {
    読む(植物, ファイル);
  }
  for (const ファイル of fs.readdirSync(path.join(植物, "器官の絵")).filter((名前) => 名前.endsWith(".js")).sort()) {
    読む(path.join(植物, "器官の絵"), ファイル);
  }
  const 飾りの形 = path.join(共有のフォルダー, "飾りの形");
  読む(飾りの形, "二重線の輪郭.js");
  for (const ファイル of fs.readdirSync(飾りの形).filter((名前) => 名前.endsWith(".js") && 名前 !== "二重線の輪郭.js").sort()) {
    読む(飾りの形, ファイル);
  }
  const 場面 = path.join(最終モックのフォルダー, "場面");
  読む(場面, "場面_インスペクターの下.js");
  読む(場面, "場面_プロジェクトの右下.js");
  // 飾りの形の経路は、SVG の文字列でなく、丸める前の点の列で受ける。
  vm.runInContext("二重線の輪郭.to経路 = (点List, 閉じるか) => ({ 点: 点List.map((p) => [p.x, p.y]), 閉じる: 閉じるか });", 文脈);
  return (式) => vm.runInContext(式, 文脈);
}

// ---------------------------------------------------------------- 器官の絵

// Rust の example(座標の比べ足場.rs)の 器官の一覧 と同じ値。基準の長さは 100。
const 器官の定義List = [
  ["アイビーの葉", { 大きさ: 0.11 }],
  ["アイリスの花", { 大きさ: 0.2 }],
  ["アイリスの葉", { 長さ: 0.34, 幅: 0.05, 反り: -0.6 }],
  ["クローバーの葉", { 大きさ: 0.12, 色合い: 1 }],
  ["クローバーの花", { 大きさ: 0.09 }],
  ["ケシの花", { 大きさ: 0.2, 開きの上限: 0.9 }],
  ["ケシの葉", { 長さ: 0.2, 幅: 0.06 }],
  ["ケシの実", { 大きさ: 0.08 }],
  ["シダの小葉", { 長さ: 0.12, 幅: 0.04, 側: 1, 金の混ざり: 0.3 }],
  ["ゼンマイ", { 半径: 0.07, 巻く向き: -1 }],
  [
    "実の房",
    {
      実List: [
        { x: -0.1, y: -0.038, r: 0.033 },
        { x: -0.04, y: -0.086, r: 0.036 },
        { x: 0.02, y: -0.048, r: 0.034 },
        { x: -0.06, y: 0.03, r: 0.032 }
      ]
    }
  ],
  ["巻きひげ", { 半径: 0.1, 巻き数: 1.3, 巻く向き: 1 }],
  ["月桂樹の葉", { 長さ: 0.14, 幅: 0.05, 反り: 0.2 }],
  ["月桂樹の実", { 大きさ: 0.04 }],
  ["朝顔の花", { 大きさ: 0.3, 開きの上限: 0.8 }],
  ["朝顔の葉", { 大きさ: 0.17 }],
  ["百合の花", { 大きさ: 0.72, 種: 37 }],
  ["百合の葉", { 長さ: 0.28, 幅: 0.04, 反り: -0.6, 葉の色: "#98a96c" }],
  ["百合の蕾", { 長さ: 0.14, 幅: 0.034 }],
  ["薔薇の花", { 大きさ: 0.24, 開きの上限: 0.85 }],
  ["薔薇の葉", { 長さ: 0.14 }],
  ["薔薇の棘", { 大きさ: 0.035 }],
  ["藤の花", { 大きさ: 0.09, 開きの上限: 0.9 }],
  ["藤の葉", { 長さ: 0.2, 垂れ: 0.5 }],
  ["麦の穂", { 大きさ: 0.16 }],
  ["麦の葉", { 長さ: 0.3, 幅: 0.03, 垂れ: -0.4 }]
];

function 器官の絵を記録する(評価) {
  const 器官の絵Map = 評価("器官の絵Map");
  const 結果 = [];
  for (const [名前, 定義] of 器官の定義List) {
    for (const 開き of [0.5, 1.0]) {
      const ctx = new 記録するCtx();
      // Rust の 器官の姿::局所の絵を描く と同じく、線の端と継ぎ目を丸にして描き始める。
      ctx.lineCap = "round";
      ctx.lineJoin = "round";
      器官の絵Map.get(名前).render(ctx, { x: 0, y: 0 }, 0, 定義, 開き, 基準の長さ);
      結果.push({ 名前: `${名前} 開き${開き}`, 操作: ctx.操作List });
    }
  }
  return 結果;
}

// ---------------------------------------------------------------- 場面

const 場面の名前List = [
  ["インスペクターの下", "場面_インスペクターの下"],
  ["プロジェクトの右下", "場面_プロジェクトの右下"]
];
const 大きさList = [
  [320, 240],
  [180, 420]
];
const 成長の割合List = [0.35, 1.0];
const 揺れList = [
  ["揺れ0", false, 0],
  ["揺れ1.7s", true, 1.7]
];

function 場面を記録する(評価) {
  const 配置した場面 = 評価("配置した場面");
  const render茎 = 評価("render茎");
  const 色の表 = 評価("色");
  const 器官の絵Map = 評価("器官の絵Map");
  const 結果 = [];
  for (const [場面の名前, 変数名] of 場面の名前List) {
    const 定義 = 評価(変数名);
    for (const [幅, 高さ] of 大きさList) {
      const 配置 = 配置した場面.from定義(定義, 幅, 高さ);
      for (const 割合 of 成長の割合List) {
        for (const [揺れの名前, 揺らすか, 経過秒] of 揺れList) {
          const 時刻 = 割合 * 配置.全体の時間;
          const 基準の揺れ = 揺らすか ? Math.sin(経過秒 * 定義.揺れの速さ + 定義.揺れの位相) * 割合 : 0;
          const 描くものList = [];
          for (const 根 of 配置.根List) 根.描くものを集める(null, 時刻, 基準の揺れ, 描くものList);
          描くものList.sort((a, b) => a.奥行き - b.奥行き || a.層 - b.層 || a.番号 - b.番号);
          const 姿List = 描くものList.map((描くもの) => {
            if (描くもの.茎) {
              const 茎の定義 = 描くもの.茎.定義;
              const 太さ = 茎の定義.太さ * (0.55 + 0.45 * 描くもの.伸び);
              const ctx = new 記録するCtx();
              render茎(ctx, 描くもの.曲線, 描くもの.伸び, 太さ, 茎の定義.先の太さ ?? 0.8, 茎の定義.芯の色 ?? 色の表.茎の中間色);
              const { p0, p1, p2, p3 } = 描くもの.曲線;
              return {
                種別: "茎",
                奥行き: 描くもの.奥行き,
                曲線: [p0, p1, p2, p3].map((点) => [点.x, 点.y]),
                伸び: 描くもの.伸び,
                操作: ctx.操作List
              };
            }
            return {
              種別: "器官",
              奥行き: 描くもの.奥行き,
              層: 描くもの.層,
              点: [描くもの.点.x, 描くもの.点.y],
              向き: 描くもの.向き,
              開き: 描くもの.開き
            };
          });
          結果.push({ 名前: `${場面の名前} ${幅}x${高さ} 成長${割合} ${揺れの名前}`, 全体の時間: 配置.全体の時間, 姿: 姿List });
        }
      }
    }
  }
  void 器官の絵Map;
  return 結果;
}

// ---------------------------------------------------------------- 飾りの形

function 形を記録する(評価) {
  const 結果 = [];
  const 足す = (名前, 二重線) => 結果.push({ 名前, 外の線: 二重線.外の線, 内の線: 二重線.内の線 });
  const パネルの枠 = 評価("calcパネルの枠の二重線");
  for (const [番号, 枠] of [
    [1, { 幅: 400, 高さ: 300, タブの左: 120, タブの右: 260, タブの上: 4, タブの底: 34 }],
    [2, { 幅: 260, 高さ: 180, タブの左: 6, タブの右: 110, タブの上: 2, タブの底: 30 }]
  ]) {
    足す(`パネルの枠${番号}`, パネルの枠(枠));
  }
  const 奥のタブ = 評価("calc奥のタブの二重線");
  足す("奥のタブ1", 奥のタブ({ 左: 130, 右: 250, 上: 6, 底: 34 }));
  足す("奥のタブ2", 奥のタブ({ 左: 20, 右: 118, 上: 4, 底: 32 }));
  const 大きさで作る形List = [
    ["主ボタン", "calc主ボタンの二重線", [[160, 40], [96, 56]]],
    ["丸いボタン", "calc丸いボタンの二重線", [[44, 44], [30, 30]]],
    ["入力欄", "calc入力欄の二重線", [[200, 34], [120, 30]]],
    ["選択の欄", "calc選択の欄の二重線", [[200, 34], [120, 30]]],
    ["チェックの箱", "calcチェックの箱の二重線", [[22, 22], [30, 30]]],
    ["折りたたみの見出し", "calc折りたたみの見出しの二重線", [[240, 36], [150, 28]]],
    ["ダイアログ", "calcダイアログの二重線", [[360, 240], [220, 160]]],
    ["切り替えの群", "calc切り替えの群の二重線", [[240, 36], [160, 30]]],
    ["再生の連結ボタン", "calc再生の連結ボタンの二重線", [[200, 56], [130, 40]]]
  ];
  for (const [名前, 関数名, 大きさList] of 大きさで作る形List) {
    const 関数 = 評価(関数名);
    大きさList.forEach(([幅, 高さ], 番号) => 足す(`${名前}${番号 + 1}`, 関数(幅, 高さ)));
  }
  return 結果;
}

function 出力する(出力先) {
  fs.mkdirSync(出力先, { recursive: true });
  const 評価 = モックを読み込む();
  const 書く = (名前, 値) => fs.writeFileSync(path.join(出力先, `js_${名前}`), JSON.stringify(値));
  書く(場面の出力名, 場面を記録する(評価));
  書く(器官の出力名, 器官の絵を記録する(評価));
  書く(形の出力名, 形を記録する(評価));
  console.log(`JS の側の出力を ${出力先} へ書いた`);
}

// ---------------------------------------------------------------- 照合

function 照合する(Rustの出力先, JSの出力先, 結果の出力先) {
  const 集計 = { 比べた数: 0, 合った数: 0, 最大の差: 0, 合わなかった一覧: [], 種類ごと: {} };
  const 読む = (フォルダー, 接頭辞, 名前) => JSON.parse(fs.readFileSync(path.join(フォルダー, `${接頭辞}${名前}`), "utf8"));
  for (const [種類, 名前] of [["場面", 場面の出力名], ["器官", 器官の出力名], ["形", 形の出力名]]) {
    const rust = 読む(Rustの出力先, "rust_", 名前);
    const js = 読む(JSの出力先, "js_", 名前);
    const 種類の集計 = { 比べた数: 0, 合った数: 0 };
    集計.種類ごと[種類] = 種類の集計;
    if (rust.length !== js.length) 合わなかった(集計, 種類の集計, `${種類}`, `件数 Rust ${rust.length} / JS ${js.length}`);
    const 件数 = Math.min(rust.length, js.length);
    for (let 番号 = 0; 番号 < 件数; 番号++) {
      比べる(rust[番号], js[番号], `${種類}[${番号}:${rust[番号].名前}]`, 集計, 種類の集計);
    }
  }
  const 行List = [];
  行List.push("# 座標の比べの結果", "", `許す差: ${許す差}(絶対値)`, "", "| 種類 | 比べた値の数 | 合った数 | 合わなかった数 |", "|---|---|---|---|");
  for (const [種類, 値] of Object.entries(集計.種類ごと)) 行List.push(`| ${種類} | ${値.比べた数} | ${値.合った数} | ${値.比べた数 - 値.合った数} |`);
  行List.push(`| 全部 | ${集計.比べた数} | ${集計.合った数} | ${集計.比べた数 - 集計.合った数} |`, "", `合った値の最大の差: ${集計.最大の差}`, "");
  if (集計.合わなかった一覧.length === 0) 行List.push("合わなかった値は無い。");
  else {
    行List.push(`合わなかった値(先頭の${Math.min(300, 集計.合わなかった一覧.length)}件。全部で${集計.合わなかった一覧.length}件):`, "");
    for (const 行 of 集計.合わなかった一覧.slice(0, 300)) 行List.push(`- ${行}`);
  }
  const 結果のファイル = path.join(結果の出力先, "照合の結果.md");
  fs.writeFileSync(結果のファイル, `${行List.join("\n")}\n`);
  console.log(行List.slice(0, 12).join("\n"));
  console.log(`結果: ${結果のファイル}`);
}

function 合わなかった(集計, 種類の集計, 場所, 内容) {
  集計.比べた数++;
  種類の集計.比べた数++;
  集計.合わなかった一覧.push(`${場所}: ${内容}`);
}

function 合った(集計, 種類の集計, 差) {
  集計.比べた数++;
  集計.合った数++;
  種類の集計.比べた数++;
  種類の集計.合った数++;
  if (差 > 集計.最大の差) 集計.最大の差 = 差;
}

function 比べる(rust, js, 場所, 集計, 種類の集計) {
  if (rust === null || js === null || rust === undefined || js === undefined) {
    if (rust === js) 合った(集計, 種類の集計, 0);
    else 合わなかった(集計, 種類の集計, 場所, `Rust ${JSON.stringify(rust)} / JS ${JSON.stringify(js)}`);
    return;
  }
  if (typeof rust === "number" && typeof js === "number") {
    const 差 = Math.abs(rust - js);
    if (差 <= 許す差) 合った(集計, 種類の集計, 差);
    else 合わなかった(集計, 種類の集計, 場所, `Rust ${rust} / JS ${js} / 差 ${差}`);
    return;
  }
  if (Array.isArray(rust) && Array.isArray(js)) {
    if (rust.length !== js.length) 合わなかった(集計, 種類の集計, 場所, `長さ Rust ${rust.length} / JS ${js.length}`);
    const 長さ = Math.min(rust.length, js.length);
    for (let 番号 = 0; 番号 < 長さ; 番号++) 比べる(rust[番号], js[番号], `${場所}[${番号}]`, 集計, 種類の集計);
    return;
  }
  if (typeof rust === "object" && typeof js === "object" && !Array.isArray(rust) && !Array.isArray(js)) {
    for (const 鍵 of new Set([...Object.keys(rust), ...Object.keys(js)])) {
      if (!(鍵 in rust) || !(鍵 in js)) 合わなかった(集計, 種類の集計, `${場所}.${鍵}`, `項目が片方に無い(Rust ${鍵 in rust} / JS ${鍵 in js})`);
      else 比べる(rust[鍵], js[鍵], `${場所}.${鍵}`, 集計, 種類の集計);
    }
    return;
  }
  if (rust === js) 合った(集計, 種類の集計, 0);
  else 合わなかった(集計, 種類の集計, 場所, `Rust ${JSON.stringify(rust)} / JS ${JSON.stringify(js)}`);
}

// ---------------------------------------------------------------- 入口

const [, , 動作, ...引数] = process.argv;
if (動作 === "出力") 出力する(引数[0]);
else if (動作 === "照合") 照合する(引数[0], 引数[1], 引数[2] ?? 引数[1]);
else {
  console.error("使い方: 出力 <出力先> | 照合 <Rustの出力> <JSの出力> [結果の出力先]");
  process.exit(1);
}
