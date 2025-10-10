import { describe, it, expect } from 'vitest';
import { createClient } from './createClient';

describe('createClient', () => {
  it('should create a client instance', () => {
    const client = createClient();
    expect(client).toBeDefined();
  });
});
