function Bench {
    param(
        [Parameter(Mandatory=$true)] [scriptblock]$Cmd,
        [int]$Warmup = 5,
        [int]$Runs   = 30
    )

    # warmup
    1..$Warmup | ForEach-Object { & $Cmd | Out-Null }

    $times = @()
    1..$Runs | ForEach-Object {
        $ts = Measure-Command { & $Cmd | Out-Null }
        $times += $ts.TotalMilliseconds
    }

    $avg = ($times | Measure-Object -Average).Average
    $min = ($times | Measure-Object -Minimum).Minimum
    $max = ($times | Measure-Object -Maximum).Maximum

    # stddev
    $variance = ($times | ForEach-Object { ($_ - $avg) * ($_ - $avg) } | Measure-Object -Sum).Sum / $times.Count
    $stddev = [math]::Sqrt($variance)

    [pscustomobject]@{
        Runs = $Runs
        AvgMs = [math]::Round($avg, 3)
        StdMs = [math]::Round($stddev, 3)
        MinMs = [math]::Round($min, 3)
        MaxMs = [math]::Round($max, 3)
    }
}

# Example commands (adjust paths/args)
$rustCmd  = { & "D:\Projects\cryptopals\set1_challenge6.exe" > $null }
$asmCmd = { & "D:\Projects\cryptopals\set1_challenge6_idiomatic.exe" > $null }

Bench $rustCmd
Bench $asmCmd
