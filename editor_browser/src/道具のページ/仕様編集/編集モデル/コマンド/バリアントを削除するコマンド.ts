import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

// 最後の1つは消さない。
export class バリアントを削除するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly バリアント位置: number,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => {
            if (シート.バリアント一覧.length <= 1) return シート
            return シート.バリアントを削除する(this.バリアント位置)
        })
    }
}
