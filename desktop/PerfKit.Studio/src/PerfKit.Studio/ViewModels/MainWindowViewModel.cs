// SPDX-License-Identifier: MIT OR Apache-2.0
using System.Collections.ObjectModel;
using System.ComponentModel;
using System.Runtime.CompilerServices;
using PerfKit.Studio.Contracts;

namespace PerfKit.Studio.ViewModels;

public abstract class ViewModelBase : INotifyPropertyChanged
{
    public event PropertyChangedEventHandler? PropertyChanged;

    protected bool SetField<T>(ref T field, T value, [CallerMemberName] string? propertyName = null)
    {
        if (EqualityComparer<T>.Default.Equals(field, value))
        {
            return false;
        }
        field = value;
        PropertyChanged?.Invoke(this, new PropertyChangedEventArgs(propertyName));
        return true;
    }
}

/// <summary>
/// Foundation MVVM ViewModel for Performance Studio. Consumes pre-computed reports
/// from the Rust core without reimplementing statistical estimators.
/// </summary>
public sealed class MainWindowViewModel : ViewModelBase
{
    private readonly IBenchmarkImporter? _importer;
    private string _statusMessage = "Foundation ready (awaiting DESK stage UI and analyzer reports).";
    private SessionMetadataDto? _selectedSession;
    private FramePacingSummaryDto? _pacingSummary;
    private ComparisonSummaryDto? _comparisonSummary;

    public MainWindowViewModel(IBenchmarkImporter? importer = null)
    {
        _importer = importer;
    }

    public string Title => "PS5-PerfKit Performance Studio (.NET 10 / Avalonia)";

    public ObservableCollection<SessionMetadataDto> Sessions { get; } = [];

    public string StatusMessage
    {
        get => _statusMessage;
        private set => SetField(ref _statusMessage, value);
    }

    public SessionMetadataDto? SelectedSession
    {
        get => _selectedSession;
        set => SetField(ref _selectedSession, value);
    }

    public FramePacingSummaryDto? PacingSummary
    {
        get => _pacingSummary;
        set => SetField(ref _pacingSummary, value);
    }

    public ComparisonSummaryDto? ComparisonSummary
    {
        get => _comparisonSummary;
        set => SetField(ref _comparisonSummary, value);
    }

    public async Task ImportDirectoryAsync(string directory, CancellationToken cancellationToken = default)
    {
        if (_importer is null)
        {
            StatusMessage = "No benchmark importer configured.";
            return;
        }
        var discovered = await _importer.DiscoverAsync(directory, cancellationToken);
        Sessions.Clear();
        foreach (var item in discovered)
        {
            Sessions.Add(item);
        }
        SelectedSession = Sessions.FirstOrDefault();
        StatusMessage = $"Loaded {Sessions.Count} session(s) from analyzer contract.";
    }
}
