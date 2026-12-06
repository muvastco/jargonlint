# zork line comment
def zork [count: int, --verbose] {
    let zork_total = $count + 1
    let message = $"zork text (zork_total)"
    if $verbose {
        print $message
    }
    ls | where size > 1kb | each { |row| $row.name }
    r#'zork raw text'#
}
