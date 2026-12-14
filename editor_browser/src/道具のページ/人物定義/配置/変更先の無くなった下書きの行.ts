import { DivC, SpanC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import { 変更先の呼び名 } from '../操作/index.ts'
import type { 下書き, 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 下書きの行のクラス } from './style.css.ts'

// 変更先の無くなった下書きの行とは、変更先の対象が無くなった下書き1つの欄の呼び名と文と、捨てるボタンを並べた1行のことである。
// 文は HTML として解釈せず、文字として出す。
export class 変更先の無くなった下書きの行 extends DivC {
    constructor(下書き: 下書き, 状態: 人物定義のページの状態) {
        super({ class: 下書きの行のクラス })
        const 文言 = new SpanC().setTextContent(`${変更先の呼び名(下書き.変更先)}の対象が無くなったため、打っていた文を送れない: 「${下書き.文}」`)
        this.childs([文言, new 押せるボタン('捨てる').onClick(() => 状態.下書きを捨てる(下書き.変更先))])
    }
}
