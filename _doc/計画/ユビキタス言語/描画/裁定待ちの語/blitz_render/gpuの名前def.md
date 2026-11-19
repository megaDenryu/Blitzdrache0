# 裁定待ちの語(描画・blitz_render/gpuの名前def)

裁定待ちの語とは、実装の途中でAIが作り、オーナーの裁定をまだ受けていない語のことである。合意済みの語彙ではない。書き方は `_doc/計画/ユビキタス言語/README.md` にある。


## 出典の節: レンダラーの観測の口の直し(PR #245 の U5r の直し)

| 語 | 区切られたドメイン | 暫定の定義 | 使っている場所 | 既存語で表せないと考えた理由 | Gemini のチェック | Gemini の改名案 |
|---|---|---|---|---|---|---|
| GPUの名前(型の名前)・gpuの名前(レンダラーの読み出しの名前)・gpuの名前を読み出す(物理デバイス問い合わせのメソッドの名前) | 描画 | GPUの名前とは、物理デバイスの選定が選んだGPUについて、ドライバが報告する名前(Vulkan の `VkPhysicalDeviceProperties::deviceName`)のことである | `crates/blitz_render/src/gpuの名前def.rs`・`crates/blitz_render/src/renderer/レンダラーの観測def.rs`・`crates/blitz_render/src/vulkan/gpuの装置/物理デバイス問い合わせdef.rs` | 選定の候補の`機材名`は選ぶ前の候補の名前を裸の文字列で持ち、公開の型ではない。計測の報告がどのGPUで測ったかを書くための、選んだGPUの名前の公開の型が要った | x | 変えない |
