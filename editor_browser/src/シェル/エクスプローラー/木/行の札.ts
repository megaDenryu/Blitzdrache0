import { SpanC, 表示切替 } from 'sengen-ui'

// 行の札とは、行の名前の横に出す、種類の見出しや自動保存の文を入れる小さな文字の札のことである。文が無いときは隠す。
export class 行の札 extends SpanC {
    constructor(見た目のクラス: string) {
        super({ class: 見た目のクラス })
    }

    文を置く(文: string | null): this {
        return this.setTextContent(文 ?? '').toggleAttribute(表示切替.attribute, 文 === null, 表示切替.value.hidden)
    }
}
