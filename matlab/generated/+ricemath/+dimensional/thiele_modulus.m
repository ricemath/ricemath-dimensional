function varargout = thiele_modulus(varargin)
% THIELE_MODULUS Call the C thiele_modulus function.
% Usage: out = ricemath.dimensional.thiele_modulus(l, k, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('thiele_modulus', varargin{:});
end
