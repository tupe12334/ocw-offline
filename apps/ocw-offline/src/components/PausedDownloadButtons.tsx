interface PausedDownloadButtonsProps {
  courseId: number;
  isActionDisabled: boolean;
  onResume: (courseId: number) => void;
  onStop: (courseId: number, deleteFiles: boolean) => void;
}

export function PausedDownloadButtons({
  courseId,
  isActionDisabled,
  onResume,
  onStop,
}: PausedDownloadButtonsProps) {
  return (
    <>
      <button
        className="btn-resume"
        onClick={() => onResume(courseId)}
        disabled={isActionDisabled}
      >
        ▶️ Resume
      </button>
      <button
        className="btn-stop-keep"
        onClick={() => onStop(courseId, false)}
        disabled={isActionDisabled}
      >
        ⏹️ Stop (Keep Files)
      </button>
      <button
        className="btn-stop-delete"
        onClick={() => onStop(courseId, true)}
        disabled={isActionDisabled}
      >
        🗑️ Stop & Delete
      </button>
    </>
  );
}
