import type { キー割り当て表 } from '../ページの状態/index.ts'

// 既定のキー割り当てとは、端末にキー割り当てを置いていないときに使う、ショートカットの操作とキー組み合わせの対応表のことである。
// 既定は、ブラウザが先取りせず、打ち消せることを優先して選ぶ。Ctrl+T と Ctrl+N は、ブラウザが先取りして打ち消せないため使わない。
// Alt を使う組み合わせも、ブラウザのメニュー操作と日本語入力が先取りして、ページへ届かないことがあるため使わない。
export const 既定のキー割り当て: キー割り当て表 = {
    場面区切りを入れる: { ctrl: true, shift: false, alt: false, キー: 'Enter' },
    ブロックの種類を切り替える: { ctrl: true, shift: true, alt: false, キー: 'k' },
    ブロックを消す: { ctrl: true, shift: true, alt: false, キー: 'd' },
    章を足す: { ctrl: true, shift: true, alt: false, キー: 'Enter' },
    前の章へ移る: { ctrl: true, shift: false, alt: false, キー: 'ArrowUp' },
    次の章へ移る: { ctrl: true, shift: false, alt: false, キー: 'ArrowDown' },
}
