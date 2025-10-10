import { describe, it, expect } from 'vitest';
import { ThemeContextError } from './ThemeContextError';

describe('ThemeContextError', () => {
  it('should create error with correct message', () => {
    const error = new ThemeContextError('Test error message');
    expect(error.message).toBe('Test error message');
  });

  it('should have correct error name', () => {
    const error = new ThemeContextError('Test error');
    expect(error.name).toBe('ThemeContextError');
  });

  it('should be instance of Error', () => {
    const error = new ThemeContextError('Test error');
    expect(error).toBeInstanceOf(Error);
  });
});
