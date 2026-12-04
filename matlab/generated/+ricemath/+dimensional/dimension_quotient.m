function out = dimension_quotient(varargin)
% DIMENSION_QUOTIENT Call the C dimension_quotient function.
% Usage: out = ricemath.dimensional.dimension_quotient(a, b)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('dimension_quotient', varargin{:});
end
