function out = rational_checked_sub(varargin)
% RATIONAL_CHECKED_SUB Call the C rational_checked_sub function.
% Usage: out = ricemath.dimensional.rational_checked_sub(a, b)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('rational_checked_sub', varargin{:});
end
