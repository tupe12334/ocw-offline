interface ActiveDownloadButtonsProps {
  courseId: number;
  isActionDisabled: boolean;
  onPause: (courseId: number) => void;
  onStop: (courseId: number, deleteFiles: boolean) => void;
}

export function ActiveDownloadButtons({
  courseId,
  isActionDisabled,
  onPause,
  onStop,
}: ActiveDownloadButtonsProps) {
  return (
    <>
      <button
        className="btn-pause"
        onClick={() => onPause(courseId)}
        disabled={isActionDisabled}
      >
        ⏸️ Pause
      </button>
      <button
        className="btn-stop"
        onClick={() => onStop(courseId, false)}
        disabled={isActionDisabled}
      >
        ⏹️ Stop
      </button>
    </>
  );
}
