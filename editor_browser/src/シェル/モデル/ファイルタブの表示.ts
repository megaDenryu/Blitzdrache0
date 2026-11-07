// ファイルタブの表示とは、ファイルタブを画面へ映すための、変わらない写しのことである。
export interface ファイルタブの表示 {
    readonly 番号: number
    readonly 名前: string
    readonly 保存済みか: boolean
    readonly 選ばれているか: boolean
}

export function 表示の名前(表示: ファイルタブの表示): string {
    return 表示.保存済みか ? 表示.名前 : `${表示.名前}(未保存)`
}
