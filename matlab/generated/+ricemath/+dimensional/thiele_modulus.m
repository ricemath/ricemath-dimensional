function out = thiele_modulus(varargin)
% THIELE_MODULUS Call the C thiele_modulus function.
% Usage: out = ricemath.dimensional.thiele_modulus(l, k, d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('thiele_modulus', varargin{:});
end
