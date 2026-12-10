import { SpanC } from 'sengen-ui'
import type { 声の有無の素データKind } from '../../../生成/人物定義.ts'
import { 声の印のクラス, 声の印の属性 } from './style.css.ts'

const 声の印の文: Record<声の有無の素データKind, string> = { 有る: '声がある', 無い: '声が無い', 分からない: '声を調べられない' }

const 声の印の値: Record<声の有無の素データKind, string> = {
    有る: 声の印の属性.value.有る,
    無い: 声の印の属性.value.無い,
    分からない: 声の印の属性.value.分からない,
}

// 声の印とは、会話の行の横に、その行の台詞の声があるかを文で出す印のことである。色だけに頼らず、文を出す。
// 声の有無は、素データが持つ値をそのまま出す。ここでは調べない。
export class 声の印 extends SpanC {
    constructor() {
        super({ class: 声の印のクラス })
    }

    映す(声: 声の有無の素データKind): void {
        this.setTextContent(声の印の文[声])
        this.setAttribute(声の印の属性.attribute, 声の印の値[声])
    }
}
