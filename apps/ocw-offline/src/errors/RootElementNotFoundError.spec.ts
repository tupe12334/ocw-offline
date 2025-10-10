import { describe, it, expect } from 'vitest';
import { RootElementNotFoundError } from './RootElementNotFoundError';

describe('RootElementNotFoundError', () => {
  it('should create error with correct message', () => {
    const error = new RootElementNotFoundError();
    expect(error.message).toBe('Root element not found');
  });

  it('should have correct error name', () => {
    const error = new RootElementNotFoundError();
    expect(error.name).toBe('RootElementNotFoundError');
  });

  it('should be instance of Error', () => {
    const error = new RootElementNotFoundError();
    expect(error).toBeInstanceOf(Error);
  });
});
