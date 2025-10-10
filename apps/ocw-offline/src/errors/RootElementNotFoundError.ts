export class RootElementNotFoundError extends Error {
  constructor() {
    super("Root element not found");
    this.name = 'RootElementNotFoundError';
  }
}
