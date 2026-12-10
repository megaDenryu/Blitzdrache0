import { DivC, 表示切替 } from 'sengen-ui'
import { 深さの変数, 理由のクラス } from './style.css.ts'

// 理由の欄とは、選んでいる開けないファイルの行の下に出す、開けない理由の1行のことである。理由が無いときは隠す。
export class 理由の欄 extends DivC {
    constructor() {
        super({ class: 理由のクラス })
    }

    理由を置く(理由: string | null, 深さ: number): this {
        return this.setTextContent(理由 ?? '').setCssVariable(深さの変数, String(深さ)).toggleAttribute(表示切替.attribute, 理由 === null, 表示切替.value.hidden)
    }
}
