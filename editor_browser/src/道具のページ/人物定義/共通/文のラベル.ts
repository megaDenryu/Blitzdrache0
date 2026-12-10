import { SpanC } from 'sengen-ui'

// 文のラベルとは、映すたびに文を置く小さな文字の枠のことである。同じ文のときは DOM を書き換えない。
export class 文のラベル extends SpanC {
    private 文の今 = ''

    文を置く(文: string): this {
        if (文 === this.文の今) return this
        this.文の今 = 文
        return this.setTextContent(文)
    }
}
