function varargout = is_repeating_set(varargin)
% IS_REPEATING_SET Call the C is_repeating_set function.
% Usage: out = ricemath.dimensional.is_repeating_set(vars, repeating)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('is_repeating_set', varargin{:});
end
