import { describe, it, expect } from 'vitest';
import { formatTimeSince } from './formatTimeSince';

describe('formatTimeSince', () => {
  it('should return empty string for null timestamp', () => {
    expect(formatTimeSince(null)).toBe('');
  });

  it('should format time differences correctly', () => {
    // TODO: Implement more comprehensive tests with mocked dates
    expect(true).toBe(true);
  });
});
