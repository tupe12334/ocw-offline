import { OcwSearchError } from './OcwSearchError';

describe('OcwSearchError', () => {
  it('should create an error with message', () => {
    const error = new OcwSearchError('Test error');
    expect(error.message).toBe('Test error');
    expect(error.name).toBe('OcwSearchError');
  });

  it('should create an error with cause', () => {
    const cause = new Error('Original error');
    const error = new OcwSearchError('Test error', cause);
    expect(error.cause).toBe(cause);
  });
});
