function out = format_dimension(varargin)
% FORMAT_DIMENSION Call the C format_dimension function.
% Usage: out = ricemath.dimensional.format_dimension(d)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: dimensionless real array or a struct with C field names.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_dimensional_call('format_dimension', varargin{:});
end
