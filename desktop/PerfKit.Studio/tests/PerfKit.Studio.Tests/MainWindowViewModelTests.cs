// SPDX-License-Identifier: MIT OR Apache-2.0
using PerfKit.Studio.Contracts;
using PerfKit.Studio.ViewModels;
using Xunit;

namespace PerfKit.Studio.Tests;

public sealed class MainWindowViewModelTests
{
    private sealed class StubImporter(IReadOnlyList<SessionMetadataDto> items) : IBenchmarkImporter
    {
        public Task<IReadOnlyList<SessionMetadataDto>> DiscoverAsync(
            string rootDirectory,
            CancellationToken cancellationToken = default) => Task.FromResult(items);
    }

    [Fact]
    public async Task ImportDirectoryPopulatesSessionsWithoutMutatingUnavailableFields()
    {
        var session = new SessionMetadataDto(
            SessionId: "sess-001",
            SchemaVersion: "perfkit-session-1",
            BuildId: "0929a32f",
            CommitSha: "0929a32fd1736d1b75f7fb6fe5bf589629cf8e03",
            SdkSha: "6283b8bdb73b3c3ba10a923955ea14b83b93235e",
            VulkanSha: "675639157d5baffec6535c0076365dad257dd6f0",
            Hardware: "PlayStation 5 GPU (RADV NAVI21)",
            Firmware: null,
            Driver: "0x6802000",
            Scenario: "orbitalstation.balanced",
            InstrumentationMode: "LIGHT",
            ClockSource: "clock_gettime_monotonic",
            ClockDomain: "monotonic",
            ClockFrequencyHz: null,
            DroppedEvents: 0);

        var vm = new MainWindowViewModel(new StubImporter([session]));
        await vm.ImportDirectoryAsync("C:/fake/benchmarks");

        Assert.Single(vm.Sessions);
        Assert.NotNull(vm.SelectedSession);
        Assert.Null(vm.SelectedSession!.Firmware);
        Assert.Null(vm.SelectedSession!.ClockFrequencyHz);
        Assert.Contains("1 session(s)", vm.StatusMessage);
    }

    [Fact]
    public async Task MissingImporterReportsClearStatus()
    {
        var vm = new MainWindowViewModel();
        await vm.ImportDirectoryAsync("C:/fake");
        Assert.Empty(vm.Sessions);
        Assert.Contains("No benchmark importer", vm.StatusMessage);
    }

    [Fact]
    public void ComparisonDtoPreservesAllFiveVerdictStates()
    {
        var values = Enum.GetValues<AnalyzerVerdict>();
        Assert.Equal(5, values.Length);
        Assert.Contains(AnalyzerVerdict.Improved, values);
        Assert.Contains(AnalyzerVerdict.Regressed, values);
        Assert.Contains(AnalyzerVerdict.Stable, values);
        Assert.Contains(AnalyzerVerdict.Inconclusive, values);
        Assert.Contains(AnalyzerVerdict.Incompatible, values);
    }
}
