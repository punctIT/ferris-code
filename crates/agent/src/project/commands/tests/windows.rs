pub const READ: &str = "Get-Content -Encoding UTF8 a.txt";
pub const READ_NOTHING: &str = "Get-Content gone.txt";
pub const QUOTES: &str = "Write-Output \"it's `\"fine`\"\"\nWrite-Output 'two words'";
pub const FAIL: &str = "cmd /c \"echo bad & exit 3\"";
pub const GRANDCHILD: &str =
    "cmd /c \"for /l %i in (1,1,100000) do @(echo x>>beat.txt & ping -n 1 -w 1 127.0.0.1 >nul)\"";
pub const BEAT: &str = "while ($true) { Add-Content beat.txt x; Start-Sleep -Milliseconds 20 }";
pub const WRITE_OUTSIDE: &str = "Set-Content ../other/new.txt mine";
