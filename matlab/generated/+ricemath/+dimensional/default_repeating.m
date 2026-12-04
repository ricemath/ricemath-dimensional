function out = default_repeating(varargin)
% DEFAULT_REPEATING Call the C default_repeating function.
% Usage: out = ricemath.dimensional.default_repeating(vars)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('default_repeating', varargin{:});
end
