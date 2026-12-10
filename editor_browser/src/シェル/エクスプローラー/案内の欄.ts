import { DivC, 表示切替 } from 'sengen-ui'
import { 案内のクラス } from './style.css.ts'

// 案内の欄とは、エクスプローラーの木の上下に出す、案内の文1行のことである。文が無いときは隠す。
export class 案内の欄 extends DivC {
    constructor() {
        super({ class: 案内のクラス })
        this.文を置く(null)
    }

    文を置く(文: string | null): this {
        return this.setTextContent(文 ?? '').toggleAttribute(表示切替.attribute, 文 === null, 表示切替.value.hidden)
    }
}
