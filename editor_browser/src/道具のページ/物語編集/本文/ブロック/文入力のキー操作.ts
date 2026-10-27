// 押されたキーとは、文の入力欄のキー操作の判定に使う、キーボードの出来事の読み取りのことである。
export type 押されたキー = Pick<KeyboardEvent, 'key' | 'shiftKey' | 'ctrlKey' | 'altKey' | 'metaKey' | 'isComposing' | 'keyCode'>

export type キー操作 = '分割する' | '前と結合する' | '素通しする'

// 日本語入力で変換を確定する Enter は、ブラウザによって isComposing が偽で届き、キーの番号だけが 229 になる。分割してはならないため、229 も変換中として素通しする。
const 変換中のキーの番号 = 229

// キー操作を判定するとは、文の入力欄で押されたキーが、ブロックの分割か、前との結合か、ブラウザの既定に任せる素通しかを決めることである。
// 分割は、修飾キーなしの Enter である(Shift+Enter はブロックの中の改行であり、ほかの修飾キーはショートカットへ流す)。
// 前との結合は、入力位置が先頭で範囲を選んでいないときの Backspace である。
export function キー操作を判定する(キー: 押されたキー, 選択の開始: number, 選択の終わり: number): キー操作 {
    if (キー.isComposing || キー.keyCode === 変換中のキーの番号) return '素通しする'
    if (キー.key === 'Enter' && !キー.shiftKey && !キー.ctrlKey && !キー.altKey && !キー.metaKey) return '分割する'
    if (キー.key === 'Backspace' && 選択の開始 === 0 && 選択の終わり === 0) return '前と結合する'
    return '素通しする'
}
