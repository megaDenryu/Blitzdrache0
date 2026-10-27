import type { 値オブジェクト差分 } from '../値オブジェクト定義.ts'
import { シートを更新する, type 仕様文書 } from '../仕様文書.ts'
import type { I文書コマンド } from './文書コマンド.ts'

// 改名に伴うカラムの型の付け替えは仕様シートが行う（値オブジェクト参照の付け替え.ts）。
export class 値オブジェクトを変更するコマンド implements I文書コマンド {
    constructor(
        readonly シート識別子: string,
        readonly 対象位置: number,
        readonly 差分: 値オブジェクト差分,
    ) {}

    適用する(文書: 仕様文書): 仕様文書 {
        return シートを更新する(文書, this.シート識別子, シート => シート.値オブジェクトを更新する(this.対象位置, this.差分))
    }
}
