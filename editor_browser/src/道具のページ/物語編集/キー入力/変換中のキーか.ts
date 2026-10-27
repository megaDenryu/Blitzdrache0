// 変換の確認ができるキーとは、日本語入力で変換中かを見分けるために読む、キーボードの出来事の2つの値のことである。
export type 変換の確認ができるキー = Pick<KeyboardEvent, 'isComposing' | 'keyCode'>

// 日本語入力で変換を確定する Enter は、ブラウザによって isComposing が偽で届き、キーの番号だけが 229 になる。
const 変換中のキーの番号 = 229

// 変換中のキーとは、日本語入力の変換の途中で押されたキーのことである。分割やショートカットとして扱ってはならないため、呼び出し側は素通しする。
export function 変換中のキーか(キー: 変換の確認ができるキー): boolean {
    return キー.isComposing || キー.keyCode === 変換中のキーの番号
}
