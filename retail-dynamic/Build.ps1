param([Parameter(Mandatory)][string]$Reference,[Parameter(Mandatory)][string]$Out,
      [string]$VS='C:\Program Files\Microsoft Visual Studio\2022\Community')
& "$PSScriptRoot\Standalone\Build.ps1" -Reference $Reference -Out $Out -VS $VS
